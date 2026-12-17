// SPDX-License-Identifier: GPL-3.0-or-later
// HollowX Native PLT + GLES20 + Kernel/Proc/VPN Shield

use std::cell::Cell;
use std::collections::{HashMap, HashSet};
use std::ffi::{CStr, CString, c_char, c_int, c_uint, c_void};
use std::sync::atomic::{AtomicPtr, Ordering};
use std::sync::{Mutex, OnceLock};

use jni::errors::ThrowRuntimeExAndDefault;
use jni::jni_str;
use jni::sys::{JNIEnv, JNINativeMethod, jint, jobject, jstring};
use jni::{EnvUnowned};
use log::{debug, info, warn};
use zygisk_api::api::{V4, ZygiskApi};

use crate::config::{MergedAppConfig, NumberSetting, field_str};
use crate::{procmaps, sys};

const GL_VENDOR: u32 = 0x1F00;
const GL_RENDERER: u32 = 0x1F01;

const VPN_IFACE_PREFIXES: &[&[u8]] = &[
    b"tun",
    b"ppp",
    b"wg",
    b"utun",
    b"tailscale",
    b"ipsec",
    b"clash",
    b"sing",
    b"xray",
];

struct NativeConfig {
    hide_vpn: bool,
    spoof_gpu: bool,
    spoof_uname_proc: bool,
    gpu_vendor: CString,
    gpu_renderer: CString,
    gpu_vendor_str: String,
    gpu_renderer_str: String,
    vulkan_vendor_id: u32,
    uname_release: String,
    uname_version: String,
    cpuinfo_bytes: Vec<u8>,
    proc_version_bytes: Vec<u8>,
}

struct SavedIfaddrs {
    orig_head: usize,
    orig_links: Vec<(usize, usize)>,
}

static NATIVE_CFG: OnceLock<NativeConfig> = OnceLock::new();
static IFADDRS_REGISTRY: OnceLock<Mutex<HashMap<usize, SavedIfaddrs>>> = OnceLock::new();

static ORIG_GLES20_GLGETSTRING: AtomicPtr<c_void> = AtomicPtr::new(core::ptr::null_mut());
static ORIG_GETIFADDRS: AtomicPtr<c_void> = AtomicPtr::new(core::ptr::null_mut());
static ORIG_FREEIFADDRS: AtomicPtr<c_void> = AtomicPtr::new(core::ptr::null_mut());
static ORIG_UNAME: AtomicPtr<c_void> = AtomicPtr::new(core::ptr::null_mut());
static ORIG_OPENAT: AtomicPtr<c_void> = AtomicPtr::new(core::ptr::null_mut());
static ORIG_OPEN: AtomicPtr<c_void> = AtomicPtr::new(core::ptr::null_mut());
static ORIG_FOPEN: AtomicPtr<c_void> = AtomicPtr::new(core::ptr::null_mut());
static ORIG_DLSYM: AtomicPtr<c_void> = AtomicPtr::new(core::ptr::null_mut());
static ORIG_GL_GET_STRING: AtomicPtr<c_void> = AtomicPtr::new(core::ptr::null_mut());
static ORIG_EGL_GET_PROC_ADDR: AtomicPtr<c_void> = AtomicPtr::new(core::ptr::null_mut());
static ORIG_VK_GET_PROPS: AtomicPtr<c_void> = AtomicPtr::new(core::ptr::null_mut());
static ORIG_VK_GET_PROPS2: AtomicPtr<c_void> = AtomicPtr::new(core::ptr::null_mut());

thread_local! {
    static IN_FS_HOOK: Cell<bool> = const { Cell::new(false) };
}

struct FsGuard;
impl FsGuard {
    fn enter() -> Option<Self> {
        if IN_FS_HOOK.with(|c| c.get()) {
            return None;
        }
        IN_FS_HOOK.with(|c| c.set(true));
        Some(Self)
    }
}
impl Drop for FsGuard {
    fn drop(&mut self) {
        IN_FS_HOOK.with(|c| c.set(false));
    }
}

fn cstr_bytes_eq(ptr: *const c_char, target: &[u8]) -> bool {
    if ptr.is_null() {
        return false;
    }
    let bytes = unsafe { CStr::from_ptr(ptr) }.to_bytes();
    bytes == target
}

fn is_vpn_iface_name(name_ptr: *const c_char) -> bool {
    if name_ptr.is_null() {
        return false;
    }
    let name = unsafe { CStr::from_ptr(name_ptr) }.to_bytes();
    VPN_IFACE_PREFIXES
        .iter()
        .any(|prefix| name.starts_with(prefix))
}

fn contains_vpn_iface_token(line: &[u8]) -> bool {
    let trimmed = match line.iter().position(|&b| !b.is_ascii_whitespace()) {
        Some(idx) => &line[idx..],
        None => return false,
    };
    VPN_IFACE_PREFIXES
        .iter()
        .any(|prefix| trimmed.starts_with(prefix))
}

unsafe fn copy_cstr_truncate(dst: *mut c_char, dst_len: usize, src: &str) {
    if dst.is_null() || dst_len == 0 {
        return;
    }
    let bytes = src.as_bytes();
    let count = bytes.len().min(dst_len - 1);
    unsafe {
        core::ptr::write_bytes(dst, 0, dst_len);
        core::ptr::copy_nonoverlapping(bytes.as_ptr(), dst as *mut u8, count);
    }
}

// ── JNI GLES20 Hook ──────────────────────────────────────────────────────────

unsafe extern "C" fn hooked_jni_gl_get_string(
    raw_env: *mut JNIEnv,
    clazz: jobject,
    name: jint,
) -> jstring {
    if !raw_env.is_null()
        && let Some(cfg) = NATIVE_CFG.get()
        && cfg.spoof_gpu
        && (name as u32 == GL_VENDOR || name as u32 == GL_RENDERER)
    {
        let text = if name as u32 == GL_VENDOR {
            &cfg.gpu_vendor_str
        } else {
            &cfg.gpu_renderer_str
        };
        let mut out: Option<jstring> = None;
        let mut unowned = unsafe { EnvUnowned::from_raw(raw_env) };
        unowned
            .with_env(|jenv| -> Result<(), jni::errors::Error> {
                if let Ok(js) = jenv.new_string(text) {
                    out = Some(js.into_raw());
                }
                Ok(())
            })
            .resolve::<ThrowRuntimeExAndDefault>();
        if let Some(js) = out {
            return js;
        }
    }

    let orig_ptr = ORIG_GLES20_GLGETSTRING.load(Ordering::Acquire);
    if !orig_ptr.is_null() {
        let orig: unsafe extern "C" fn(*mut JNIEnv, jobject, jint) -> jstring =
            unsafe { core::mem::transmute(orig_ptr) };
        return unsafe { orig(raw_env, clazz, name) };
    }
    core::ptr::null_mut()
}

// ── Native GL / EGL / Vulkan Hooks ───────────────────────────────────────────

unsafe extern "C" fn hooked_gl_get_string(name: u32) -> *const u8 {
    if let Some(cfg) = NATIVE_CFG.get()
        && cfg.spoof_gpu
    {
        if name == GL_VENDOR {
            return cfg.gpu_vendor.as_ptr() as *const u8;
        }
        if name == GL_RENDERER {
            return cfg.gpu_renderer.as_ptr() as *const u8;
        }
    }
    let orig_ptr = ORIG_GL_GET_STRING.load(Ordering::Acquire);
    if !orig_ptr.is_null() {
        let orig: unsafe extern "C" fn(u32) -> *const u8 = unsafe { core::mem::transmute(orig_ptr) };
        return unsafe { orig(name) };
    }
    core::ptr::null()
}

unsafe fn patch_vk_physical_device_props(props_ptr: *mut u8) {
    if props_ptr.is_null() {
        return;
    }
    let Some(cfg) = NATIVE_CFG.get() else {
        return;
    };
    if !cfg.spoof_gpu {
        return;
    }
    // VkPhysicalDeviceProperties: vendorID at offset 8 (u32), deviceName[256] at offset 20
    unsafe {
        let vendor_id_ptr = props_ptr.add(8) as *mut u32;
        vendor_id_ptr.write_unaligned(cfg.vulkan_vendor_id);
        let name_ptr = props_ptr.add(20) as *mut c_char;
        copy_cstr_truncate(name_ptr, 256, &cfg.gpu_renderer_str);
    }
}

unsafe extern "C" fn hooked_vk_get_physical_device_properties(
    physical_device: *mut c_void,
    props: *mut c_void,
) {
    let orig_ptr = ORIG_VK_GET_PROPS.load(Ordering::Acquire);
    if !orig_ptr.is_null() {
        let orig: unsafe extern "C" fn(*mut c_void, *mut c_void) =
            unsafe { core::mem::transmute(orig_ptr) };
        unsafe { orig(physical_device, props) };
    }
    unsafe { patch_vk_physical_device_props(props as *mut u8) };
}

unsafe extern "C" fn hooked_vk_get_physical_device_properties2(
    physical_device: *mut c_void,
    props2: *mut c_void,
) {
    let orig_ptr = ORIG_VK_GET_PROPS2.load(Ordering::Acquire);
    if !orig_ptr.is_null() {
        let orig: unsafe extern "C" fn(*mut c_void, *mut c_void) =
            unsafe { core::mem::transmute(orig_ptr) };
        unsafe { orig(physical_device, props2) };
    }
    if !props2.is_null() {
        // VkPhysicalDeviceProperties2 header = sType (4B + pad) + pNext (ptr) = 2 * sizeof(usize)
        let offset = 2 * core::mem::size_of::<usize>();
        unsafe { patch_vk_physical_device_props((props2 as *mut u8).add(offset)) };
    }
}

unsafe extern "C" fn hooked_egl_get_proc_address(procname: *const c_char) -> *const c_void {
    let orig_ptr = ORIG_EGL_GET_PROC_ADDR.load(Ordering::Acquire);
    let resolved = if !orig_ptr.is_null() {
        let orig: unsafe extern "C" fn(*const c_char) -> *const c_void =
            unsafe { core::mem::transmute(orig_ptr) };
        unsafe { orig(procname) }
    } else {
        core::ptr::null()
    };

    if let Some(cfg) = NATIVE_CFG.get()
        && cfg.spoof_gpu
        && cstr_bytes_eq(procname, b"glGetString")
    {
        if !resolved.is_null() {
            let _ = ORIG_GL_GET_STRING.compare_exchange(
                core::ptr::null_mut(),
                resolved as *mut c_void,
                Ordering::Release,
                Ordering::Acquire,
            );
        }
        return hooked_gl_get_string as *const c_void;
    }

    resolved
}

unsafe extern "C" fn hooked_dlsym(handle: *mut c_void, symbol: *const c_char) -> *mut c_void {
    let orig_ptr = ORIG_DLSYM.load(Ordering::Acquire);
    if orig_ptr.is_null() {
        return core::ptr::null_mut();
    }
    let orig: unsafe extern "C" fn(*mut c_void, *const c_char) -> *mut c_void =
        unsafe { core::mem::transmute(orig_ptr) };
    let res = unsafe { orig(handle, symbol) };
    if res.is_null() || symbol.is_null() {
        return res;
    }

    if let Some(cfg) = NATIVE_CFG.get()
        && cfg.spoof_gpu
    {
        let sym_bytes = unsafe { CStr::from_ptr(symbol) }.to_bytes();
        if sym_bytes == b"glGetString" {
            let _ = ORIG_GL_GET_STRING.compare_exchange(
                core::ptr::null_mut(),
                res,
                Ordering::Release,
                Ordering::Acquire,
            );
            return hooked_gl_get_string as *mut c_void;
        }
        if sym_bytes == b"vkGetPhysicalDeviceProperties" {
            let _ = ORIG_VK_GET_PROPS.compare_exchange(
                core::ptr::null_mut(),
                res,
                Ordering::Release,
                Ordering::Acquire,
            );
            return hooked_vk_get_physical_device_properties as *mut c_void;
        }
        if sym_bytes == b"vkGetPhysicalDeviceProperties2"
            || sym_bytes == b"vkGetPhysicalDeviceProperties2KHR"
        {
            let _ = ORIG_VK_GET_PROPS2.compare_exchange(
                core::ptr::null_mut(),
                res,
                Ordering::Release,
                Ordering::Acquire,
            );
            return hooked_vk_get_physical_device_properties2 as *mut c_void;
        }
    }

    res
}

// ── Native Kernel / Uname Hook ───────────────────────────────────────────────

unsafe extern "C" fn hooked_uname(buf: *mut libc::utsname) -> c_int {
    let orig_ptr = ORIG_UNAME.load(Ordering::Acquire);
    let ret = if !orig_ptr.is_null() {
        let orig: unsafe extern "C" fn(*mut libc::utsname) -> c_int =
            unsafe { core::mem::transmute(orig_ptr) };
        unsafe { orig(buf) }
    } else {
        unsafe { libc::uname(buf) }
    };

    if ret == 0
        && !buf.is_null()
        && let Some(cfg) = NATIVE_CFG.get()
        && cfg.spoof_uname_proc
    {
        unsafe {
            copy_cstr_truncate(
                (*buf).release.as_mut_ptr(),
                (*buf).release.len(),
                &cfg.uname_release,
            );
            copy_cstr_truncate(
                (*buf).version.as_mut_ptr(),
                (*buf).version.len(),
                &cfg.uname_version,
            );
        }
    }
    ret
}

// ── Native VPN Interface Filter (`getifaddrs` / `freeifaddrs`) ───────────────

unsafe extern "C" fn hooked_getifaddrs(ifap: *mut *mut libc::ifaddrs) -> c_int {
    let orig_ptr = ORIG_GETIFADDRS.load(Ordering::Acquire);
    if orig_ptr.is_null() {
        return -1;
    }
    let orig: unsafe extern "C" fn(*mut *mut libc::ifaddrs) -> c_int =
        unsafe { core::mem::transmute(orig_ptr) };
    let ret = unsafe { orig(ifap) };
    if ret != 0 || ifap.is_null() {
        return ret;
    }

    let Some(cfg) = NATIVE_CFG.get() else {
        return ret;
    };
    if !cfg.hide_vpn {
        return ret;
    }

    let orig_head = unsafe { *ifap };
    if orig_head.is_null() {
        return ret;
    }

    let mut orig_links = Vec::new();
    let mut new_head: *mut libc::ifaddrs = core::ptr::null_mut();
    let mut new_tail: *mut libc::ifaddrs = core::ptr::null_mut();
    let mut has_vpn = false;

    let mut cur = orig_head;
    while !cur.is_null() {
        let next = unsafe { (*cur).ifa_next };
        orig_links.push((cur as usize, next as usize));
        let vpn = unsafe { is_vpn_iface_name((*cur).ifa_name) };
        if vpn {
            has_vpn = true;
        } else {
            unsafe { (*cur).ifa_next = core::ptr::null_mut() };
            if new_head.is_null() {
                new_head = cur;
            } else {
                unsafe { (*new_tail).ifa_next = cur };
            }
            new_tail = cur;
        }
        cur = next;
    }

    if !has_vpn {
        // Restore exact links (none changed structurally, just ensure original order)
        for (node_addr, next_ptr) in orig_links {
            unsafe { (*(node_addr as *mut libc::ifaddrs)).ifa_next = next_ptr as *mut libc::ifaddrs };
        }
        return ret;
    }

    if new_head.is_null() {
        for (node_addr, next_ptr) in orig_links {
            unsafe { (*(node_addr as *mut libc::ifaddrs)).ifa_next = next_ptr as *mut libc::ifaddrs };
        }
        unsafe { *ifap = core::ptr::null_mut() };
        let free_ptr = ORIG_FREEIFADDRS.load(Ordering::Acquire);
        if !free_ptr.is_null() {
            let orig_free: unsafe extern "C" fn(*mut libc::ifaddrs) =
                unsafe { core::mem::transmute(free_ptr) };
            unsafe { orig_free(orig_head) };
        }
        return ret;
    }

    unsafe { *ifap = new_head };
    let registry = IFADDRS_REGISTRY.get_or_init(|| Mutex::new(HashMap::new()));
    if let Ok(mut guard) = registry.lock() {
        guard.insert(
            new_head as usize,
            SavedIfaddrs {
                orig_head: orig_head as usize,
                orig_links,
            },
        );
    }

    ret
}

unsafe extern "C" fn hooked_freeifaddrs(ifa: *mut libc::ifaddrs) {
    if ifa.is_null() {
        return;
    }

    let mut target_head = ifa;
    if let Some(registry) = IFADDRS_REGISTRY.get()
        && let Ok(mut guard) = registry.lock()
        && let Some(saved) = guard.remove(&(ifa as usize))
    {
        for (node_addr, next_ptr) in saved.orig_links {
            unsafe { (*(node_addr as *mut libc::ifaddrs)).ifa_next = next_ptr as *mut libc::ifaddrs };
        }
        target_head = saved.orig_head as *mut libc::ifaddrs;
    }

    let orig_ptr = ORIG_FREEIFADDRS.load(Ordering::Acquire);
    if !orig_ptr.is_null() {
        let orig: unsafe extern "C" fn(*mut libc::ifaddrs) =
            unsafe { core::mem::transmute(orig_ptr) };
        unsafe { orig(target_head) };
    }
}

// ── Native `/proc/*` Virtualization (`openat` / `open` / `fopen`) ────────────

fn filter_proc_net_lines(raw: &[u8]) -> Vec<u8> {
    let mut out = Vec::with_capacity(raw.len());
    for line in raw.split_inclusive(|&b| b == b'\n') {
        if !contains_vpn_iface_token(line) {
            out.extend_from_slice(line);
        }
    }
    out
}

unsafe fn read_all_fd(fd: c_int) -> Vec<u8> {
    let mut buf = Vec::with_capacity(4096);
    let mut chunk = [0u8; 2048];
    loop {
        let n = unsafe { libc::read(fd, chunk.as_mut_ptr() as *mut c_void, chunk.len()) };
        if n <= 0 {
            break;
        }
        buf.extend_from_slice(&chunk[..n as usize]);
        if buf.len() > 512 * 1024 {
            break;
        }
    }
    buf
}

fn maybe_virtual_proc_fd(
    path_bytes: &[u8],
    flags: c_int,
    open_real: impl FnOnce() -> c_int,
) -> Option<c_int> {
    let Some(cfg) = NATIVE_CFG.get() else {
        return None;
    };
    if !path_bytes.starts_with(b"/proc/") || (flags & libc::O_ACCMODE) != libc::O_RDONLY {
        return None;
    }

    if cfg.spoof_uname_proc {
        if path_bytes == b"/proc/cpuinfo" {
            return sys::memfd_create_bytes(c"cpuinfo", &cfg.cpuinfo_bytes);
        }
        if path_bytes == b"/proc/version" {
            return sys::memfd_create_bytes(c"version", &cfg.proc_version_bytes);
        }
    }

    if cfg.hide_vpn
        && (path_bytes == b"/proc/net/route"
            || path_bytes == b"/proc/net/ipv6_route"
            || path_bytes == b"/proc/net/dev")
    {
        let real_fd = open_real();
        if real_fd >= 0 {
            let raw = unsafe { read_all_fd(real_fd) };
            unsafe { libc::close(real_fd) };
            let filtered = filter_proc_net_lines(&raw);
            return sys::memfd_create_bytes(c"net_proc", &filtered);
        }
    }

    None
}

unsafe extern "C" fn hooked_openat(
    dirfd: c_int,
    pathname: *const c_char,
    flags: c_int,
    mode: c_uint,
) -> c_int {
    let orig_ptr = ORIG_OPENAT.load(Ordering::Acquire);
    let call_orig = |d: c_int, p: *const c_char, f: c_int, m: c_uint| -> c_int {
        if !orig_ptr.is_null() {
            let orig: unsafe extern "C" fn(c_int, *const c_char, c_int, c_uint) -> c_int =
                unsafe { core::mem::transmute(orig_ptr) };
            unsafe { orig(d, p, f, m) }
        } else {
            unsafe { libc::openat(d, p, f, m) }
        }
    };

    if pathname.is_null() {
        return call_orig(dirfd, pathname, flags, mode);
    }

    let Some(_guard) = FsGuard::enter() else {
        return call_orig(dirfd, pathname, flags, mode);
    };

    let bytes = unsafe { CStr::from_ptr(pathname) }.to_bytes();
    if let Some(vfd) = maybe_virtual_proc_fd(bytes, flags, || call_orig(dirfd, pathname, flags, mode))
    {
        return vfd;
    }

    call_orig(dirfd, pathname, flags, mode)
}

unsafe extern "C" fn hooked_open(
    pathname: *const c_char,
    flags: c_int,
    mode: c_uint,
) -> c_int {
    let orig_ptr = ORIG_OPEN.load(Ordering::Acquire);
    let call_orig = |p: *const c_char, f: c_int, m: c_uint| -> c_int {
        if !orig_ptr.is_null() {
            let orig: unsafe extern "C" fn(*const c_char, c_int, c_uint) -> c_int =
                unsafe { core::mem::transmute(orig_ptr) };
            unsafe { orig(p, f, m) }
        } else {
            unsafe { libc::open(p, f, m) }
        }
    };

    if pathname.is_null() {
        return call_orig(pathname, flags, mode);
    }

    let Some(_guard) = FsGuard::enter() else {
        return call_orig(pathname, flags, mode);
    };

    let bytes = unsafe { CStr::from_ptr(pathname) }.to_bytes();
    if let Some(vfd) = maybe_virtual_proc_fd(bytes, flags, || call_orig(pathname, flags, mode)) {
        return vfd;
    }

    call_orig(pathname, flags, mode)
}

unsafe extern "C" fn hooked_fopen(pathname: *const c_char, mode: *const c_char) -> *mut libc::FILE {
    let orig_ptr = ORIG_FOPEN.load(Ordering::Acquire);
    let call_orig = |p: *const c_char, m: *const c_char| -> *mut libc::FILE {
        if !orig_ptr.is_null() {
            let orig: unsafe extern "C" fn(*const c_char, *const c_char) -> *mut libc::FILE =
                unsafe { core::mem::transmute(orig_ptr) };
            unsafe { orig(p, m) }
        } else {
            unsafe { libc::fopen(p, m) }
        }
    };

    if pathname.is_null() || mode.is_null() {
        return call_orig(pathname, mode);
    }

    let mode_bytes = unsafe { CStr::from_ptr(mode) }.to_bytes();
    if !mode_bytes.starts_with(b"r") || mode_bytes.contains(&b'+') {
        return call_orig(pathname, mode);
    }

    let Some(_guard) = FsGuard::enter() else {
        return call_orig(pathname, mode);
    };

    let bytes = unsafe { CStr::from_ptr(pathname) }.to_bytes();
    if let Some(vfd) = maybe_virtual_proc_fd(bytes, libc::O_RDONLY, || unsafe {
        libc::openat(libc::AT_FDCWD, pathname, libc::O_RDONLY, 0)
    }) {
        let file = unsafe { libc::fdopen(vfd, mode) };
        if !file.is_null() {
            return file;
        }
        unsafe { libc::close(vfd) };
    }

    call_orig(pathname, mode)
}

// ── Setup & Helpers ──────────────────────────────────────────────────────────

fn encode_dev(dev_str: &str) -> Option<u64> {
    let (maj_s, min_s) = dev_str.split_once(':')?;
    let maj = u64::from_str_radix(maj_s, 16).ok()?;
    let min = u64::from_str_radix(min_s, 16).ok()?;
    Some(((maj & 0xfff) << 8) | (min & 0xff) | ((maj & !0xfff) << 32) | ((min & !0xff) << 12))
}

fn cstr_from_array(arr: &[c_char]) -> String {
    let len = arr.iter().position(|&c| c == 0).unwrap_or(arr.len());
    let bytes: Vec<u8> = arr[..len].iter().map(|&c| c as u8).collect();
    String::from_utf8_lossy(&bytes).into_owned()
}

fn build_uname_strings(merged: &MergedAppConfig) -> (String, String) {
    let mut u: libc::utsname = unsafe { core::mem::zeroed() };
    let host_ok = unsafe { libc::uname(&mut u) } == 0;
    let host_rel = if host_ok {
        cstr_from_array(&u.release)
    } else {
        String::new()
    };
    let host_ver = if host_ok {
        cstr_from_array(&u.version)
    } else {
        String::new()
    };

    let rel_lower = host_rel.to_ascii_lowercase();
    let dirty_markers = [
        "magisk", "ksu", "kernelsu", "apatch", "sukisu", "lineage", "crdroid", "dirty", "alpha",
        "evox", "pixelos", "aospa", "custom",
    ];
    let has_dirty_rel = dirty_markers.iter().any(|m| rel_lower.contains(m));

    let sdk = merged.sdk_int.and_then(NumberSetting::value).unwrap_or(34);
    let default_rel = match sdk {
        35.. => "6.6.30-android15-8-g1a2b3c4d",
        34 => "6.1.99-android14-11-g8a4e2c1d",
        33 => "5.15.148-android13-8-g4f7b1a9e",
        _ => "5.10.198-android12-9-g2c9d7e3a",
    };

    let final_rel = if !host_rel.is_empty() && !has_dirty_rel {
        host_rel
    } else {
        default_rel.to_string()
    };

    let ver_lower = host_ver.to_ascii_lowercase();
    let has_dirty_ver = dirty_markers.iter().any(|m| ver_lower.contains(m));
    let final_ver = if !host_ver.is_empty() && !has_dirty_ver {
        host_ver
    } else {
        "#1 SMP PREEMPT Thu Jan 1 00:00:00 UTC 2024".to_string()
    };

    (final_rel, final_ver)
}

fn build_cpuinfo(merged: &MergedAppConfig) -> Vec<u8> {
    let cores = unsafe { libc::sysconf(libc::_SC_NPROCESSORS_ONLN) }.clamp(1, 16) as usize;
    let hw = field_str(&merged.hardware)
        .or_else(|| field_str(&merged.soc_model))
        .unwrap_or("qcom");
    let mut out = String::with_capacity(1024);
    for idx in 0..cores {
        out.push_str(&format!(
            "processor	: {idx}
             BogoMIPS	: 38.40
             Features	: fp asimd evtstrm aes pmull sha1 sha2 crc32 atomics fphp asimdhp
             CPU implementer	: 0x41
             CPU architecture: 8
             CPU variant	: 0x1
             CPU part	: 0xd40
             CPU revision	: 1

"
        ));
    }
    out.push_str(&format!("Hardware	: {hw}
"));
    out.into_bytes()
}

fn preload_origin_symbols() {
    let mut map: [(&CStr, &AtomicPtr<c_void>); 8] = [
        (c"getifaddrs", &ORIG_GETIFADDRS),
        (c"freeifaddrs", &ORIG_FREEIFADDRS),
        (c"uname", &ORIG_UNAME),
        (c"openat", &ORIG_OPENAT),
        (c"open", &ORIG_OPEN),
        (c"fopen", &ORIG_FOPEN),
        (c"dlsym", &ORIG_DLSYM),
        (c"eglGetProcAddress", &ORIG_EGL_GET_PROC_ADDR),
    ];
    for (sym, atomic) in &mut map {
        if atomic.load(Ordering::Acquire).is_null()
            && let Some(ptr) = unsafe { sys::dlsym_default(sym) }
        {
            atomic.store(ptr, Ordering::Release);
        }
    }
    for (sym, atomic) in [
        (c"glGetString", &ORIG_GL_GET_STRING),
        (c"vkGetPhysicalDeviceProperties", &ORIG_VK_GET_PROPS),
        (c"vkGetPhysicalDeviceProperties2", &ORIG_VK_GET_PROPS2),
    ] {
        if atomic.load(Ordering::Acquire).is_null()
            && let Some(ptr) = unsafe { sys::dlsym_default(sym) }
        {
            atomic.store(ptr, Ordering::Release);
        }
    }
}

/// Installs native PLT + JNI GLES20 hooks when VPN hiding, Browser Shield, or GPU overrides
/// are configured. Returns `true` if our module `.so` must stay resident in memory.
pub fn install_native_hooks(
    api: &mut ZygiskApi<V4>,
    env: &EnvUnowned,
    merged: &MergedAppConfig,
) -> bool {
    if !merged.needs_native_hook() {
        return false;
    }

    let spoof_gpu = merged.browser_spoof
        || field_str(&merged.gpu_vendor).is_some()
        || field_str(&merged.gpu_renderer).is_some();
    let (gpu_vendor_str, gpu_renderer_str) = merged.effective_gpu_info();
    let vulkan_vendor_id = if gpu_vendor_str.eq_ignore_ascii_case("arm") {
        0x13B5
    } else if gpu_vendor_str.eq_ignore_ascii_case("samsung") {
        0x144D
    } else {
        0x5143
    };
    let gpu_vendor = CString::new(gpu_vendor_str.as_str()).unwrap_or_else(|_| c"Qualcomm".into());
    let gpu_renderer =
        CString::new(gpu_renderer_str.as_str()).unwrap_or_else(|_| c"Adreno (TM) 750".into());

    let (uname_release, uname_version) = build_uname_strings(merged);
    let proc_version_bytes = format!(
        "Linux version {uname_release} (build-user@build-host) (Android clang version 17.0.2) {uname_version}
"
    )
    .into_bytes();
    let cpuinfo_bytes = build_cpuinfo(merged);

    let cfg = NativeConfig {
        hide_vpn: merged.hide_vpn,
        spoof_gpu,
        spoof_uname_proc: merged.browser_spoof,
        gpu_vendor,
        gpu_renderer,
        gpu_vendor_str: gpu_vendor_str.clone(),
        gpu_renderer_str: gpu_renderer_str.clone(),
        vulkan_vendor_id,
        uname_release: uname_release.clone(),
        uname_version,
        cpuinfo_bytes,
        proc_version_bytes,
    };
    let _ = NATIVE_CFG.set(cfg);

    preload_origin_symbols();

    // 1) Hook Java android.opengl.GLES20.glGetString(I) if GPU spoofing enabled
    if spoof_gpu {
        let mut gles_present = false;
        let mut env_probe = unsafe { EnvUnowned::from_raw(env.as_raw()) };
        env_probe
            .with_env(|jenv| -> Result<(), jni::errors::Error> {
                if jenv.find_class(jni_str!("android/opengl/GLES20")).is_ok() {
                    gles_present = true;
                } else {
                    let _ = jenv.exception_clear();
                }
                Ok(())
            })
            .resolve::<ThrowRuntimeExAndDefault>();

        if gles_present {
            let mut methods = [JNINativeMethod {
                name: c"glGetString".as_ptr() as *mut c_char,
                signature: c"(I)Ljava/lang/String;".as_ptr() as *mut c_char,
                fnPtr: hooked_jni_gl_get_string as *mut c_void,
            }];
            let env_copy = unsafe { EnvUnowned::from_raw(env.as_raw()) };
            unsafe {
                api.hook_jni_native_methods(
                    env_copy,
                    jni_str!("android/opengl/GLES20"),
                    &mut methods,
                );
            }
            if !methods[0].fnPtr.is_null()
                && methods[0].fnPtr != (hooked_jni_gl_get_string as *mut c_void)
            {
                ORIG_GLES20_GLGETSTRING.store(methods[0].fnPtr, Ordering::Release);
            }
        }
    }

    // 2) Register PLT hooks on all non-libc mapped shared libraries in /proc/self/maps
    let Ok(maps_text) = std::fs::read_to_string(procmaps::SELF_MAPS) else {
        warn!("native_hook: unable to read /proc/self/maps for PLT registration");
        return spoof_gpu;
    };

    let self_addr = install_native_hooks as *const () as usize;
    let parsed: Vec<procmaps::Region<'_>> = procmaps::regions(&maps_text).collect();
    let self_file = parsed.iter().copied().find(|r| r.contains(self_addr));

    let mut seen_files: HashSet<(u64, u64)> = HashSet::new();
    let mut slots: Vec<(&'static AtomicPtr<c_void>, *const (), &'static mut *const ())> =
        Vec::new();

    for region in &parsed {
        if region.inode == 0 || !region.exec() {
            continue;
        }
        if let Some(sf) = self_file
            && region.same_file(&sf)
        {
            continue;
        }
        let path = region.path;
        if path.is_empty()
            || path.starts_with('[')
            || (!path.ends_with(".so") && !path.contains(".so "))
        {
            continue;
        }
        let file_name = path.rsplit('/').next().unwrap_or(path);
        if file_name.starts_with("linker")
            || file_name.starts_with("libc.so")
            || file_name.starts_with("libdl.so")
            || file_name.starts_with("libm.so")
        {
            continue;
        }

        let Some(dev) = encode_dev(region.dev) else {
            continue;
        };
        if !seen_files.insert((dev, region.inode)) {
            continue;
        }

        let dev_t_val = dev as _;
        let ino_t_val = region.inode as _;

        if merged.hide_vpn {
            for (sym, atomic, hook_fn) in [
                (
                    c"getifaddrs",
                    &ORIG_GETIFADDRS,
                    hooked_getifaddrs as *const (),
                ),
                (
                    c"freeifaddrs",
                    &ORIG_FREEIFADDRS,
                    hooked_freeifaddrs as *const (),
                ),
            ] {
                let slot: &'static mut *const () = Box::leak(Box::new(core::ptr::null()));
                unsafe {
                    api.plt_hook_register(dev_t_val, ino_t_val, sym, hook_fn, slot);
                }
                slots.push((atomic, hook_fn, slot));
            }
        }

        if merged.browser_spoof || merged.hide_vpn {
            for (sym, atomic, hook_fn) in [
                (c"openat", &ORIG_OPENAT, hooked_openat as *const ()),
                (c"open", &ORIG_OPEN, hooked_open as *const ()),
                (c"fopen", &ORIG_FOPEN, hooked_fopen as *const ()),
            ] {
                let slot: &'static mut *const () = Box::leak(Box::new(core::ptr::null()));
                unsafe {
                    api.plt_hook_register(dev_t_val, ino_t_val, sym, hook_fn, slot);
                }
                slots.push((atomic, hook_fn, slot));
            }
        }

        if merged.browser_spoof {
            let slot: &'static mut *const () = Box::leak(Box::new(core::ptr::null()));
            unsafe {
                api.plt_hook_register(dev_t_val, ino_t_val, c"uname", hooked_uname as *const (), slot);
            }
            slots.push((&ORIG_UNAME, hooked_uname as *const (), slot));
        }

        if spoof_gpu {
            for (sym, atomic, hook_fn) in [
                (
                    c"glGetString",
                    &ORIG_GL_GET_STRING,
                    hooked_gl_get_string as *const (),
                ),
                (
                    c"eglGetProcAddress",
                    &ORIG_EGL_GET_PROC_ADDR,
                    hooked_egl_get_proc_address as *const (),
                ),
                (
                    c"vkGetPhysicalDeviceProperties",
                    &ORIG_VK_GET_PROPS,
                    hooked_vk_get_physical_device_properties as *const (),
                ),
                (
                    c"vkGetPhysicalDeviceProperties2",
                    &ORIG_VK_GET_PROPS2,
                    hooked_vk_get_physical_device_properties2 as *const (),
                ),
                (
                    c"vkGetPhysicalDeviceProperties2KHR",
                    &ORIG_VK_GET_PROPS2,
                    hooked_vk_get_physical_device_properties2 as *const (),
                ),
                (c"dlsym", &ORIG_DLSYM, hooked_dlsym as *const ()),
            ] {
                let slot: &'static mut *const () = Box::leak(Box::new(core::ptr::null()));
                unsafe {
                    api.plt_hook_register(dev_t_val, ino_t_val, sym, hook_fn, slot);
                }
                slots.push((atomic, hook_fn, slot));
            }
        }
    }

    if let Err(err) = api.plt_hook_commit() {
        warn!("native_hook plt_hook_commit failed: {err:?}");
    } else {
        for (atomic, hook_fn, slot) in slots {
            let orig = *slot;
            if !orig.is_null() && orig != hook_fn {
                let _ = atomic.compare_exchange(
                    core::ptr::null_mut(),
                    orig as *mut c_void,
                    Ordering::Release,
                    Ordering::Acquire,
                );
            }
        }
        debug!(
            "native_hook PLT committed across {} mapped libraries",
            seen_files.len()
        );
    }

    info!(
        "Installed native shield (hide_vpn={}, browser_spoof={}, gpu='{gpu_vendor_str} / {gpu_renderer_str}', uname='{uname_release}')",
        merged.hide_vpn, merged.browser_spoof
    );
    true
}
