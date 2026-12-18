// SPDX-License-Identifier: GPL-3.0-or-later
// HollowX Native PLT + GLES20 + Vulkan + Sys/Proc VFS + Memory/Storage/VPN Shield

use std::cell::Cell;
use std::collections::{HashMap, HashSet};
use std::ffi::{CStr, CString, c_char, c_int, c_long, c_uint, c_ulong, c_void};
use std::sync::atomic::{AtomicPtr, Ordering};
use std::sync::{Mutex, OnceLock};

use jni::EnvUnowned;
use jni::errors::ThrowRuntimeExAndDefault;
use jni::jni_str;
use jni::sys::{JNIEnv, JNINativeMethod, jint, jobject, jstring};
use log::{debug, info, warn};
use zygisk_api::api::{V4, ZygiskApi};

use crate::config::{MergedAppConfig, NumberSetting, field_str, resolve_generator_tokens};
use crate::{procmaps, sys};

const GL_VENDOR: u32 = 0x1F00;
const GL_RENDERER: u32 = 0x1F01;
const GL_VERSION: u32 = 0x1F02;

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
    spoof_soc_sys: bool,
    need_vfs: bool,
    need_sysinfo: bool,
    need_statfs: bool,
    gpu_vendor: CString,
    gpu_renderer: CString,
    gl_version: CString,
    gpu_vendor_str: String,
    gpu_renderer_str: String,
    gl_version_str: String,
    vulkan_vendor_id: u32,
    vulkan_device_id: u32,
    uname_release: String,
    uname_version: String,
    cpuinfo_bytes: Vec<u8>,
    proc_version_bytes: Vec<u8>,
    ram_gb: Option<u32>,
    storage_gb: Option<u32>,
    uptime_base_secs: Option<u64>,
    uptime_install_mono_ns: u64,
    meminfo_bytes: Option<Vec<u8>>,
    boot_id_bytes: Option<Vec<u8>>,
    wifi_mac_bytes: Option<Vec<u8>>,
    soc_nodes: HashMap<&'static str, Vec<u8>>,
    battery_nodes: HashMap<&'static str, Vec<u8>>,
}

fn monotonic_now_ns() -> u64 {
    let mut ts = libc::timespec {
        tv_sec: 0,
        tv_nsec: 0,
    };
    if unsafe { libc::clock_gettime(libc::CLOCK_MONOTONIC, &mut ts) } == 0
        && ts.tv_sec >= 0
        && ts.tv_nsec >= 0
    {
        (ts.tv_sec as u64)
            .saturating_mul(1_000_000_000)
            .saturating_add(ts.tv_nsec as u64)
    } else {
        0
    }
}

fn current_spoofed_uptime(cfg: &NativeConfig) -> Option<(u64, u32)> {
    let base = cfg.uptime_base_secs.filter(|&u| u > 0)?;
    let elapsed_ns = monotonic_now_ns().saturating_sub(cfg.uptime_install_mono_ns);
    let elapsed_secs = elapsed_ns / 1_000_000_000;
    let centis = ((elapsed_ns % 1_000_000_000) / 10_000_000) as u32;
    Some((base.saturating_add(elapsed_secs), centis))
}

struct SavedIfaddrs {
    orig_head: usize,
    orig_links: Vec<(usize, usize)>,
}

static NATIVE_CFG: OnceLock<NativeConfig> = OnceLock::new();
static IFADDRS_REGISTRY: OnceLock<Mutex<HashMap<usize, SavedIfaddrs>>> = OnceLock::new();
static SEEN_PLT_FILES: OnceLock<Mutex<HashSet<(u64, u64)>>> = OnceLock::new();

static ORIG_GLES20_GLGETSTRING: AtomicPtr<c_void> = AtomicPtr::new(core::ptr::null_mut());
static ORIG_GETIFADDRS: AtomicPtr<c_void> = AtomicPtr::new(core::ptr::null_mut());
static ORIG_FREEIFADDRS: AtomicPtr<c_void> = AtomicPtr::new(core::ptr::null_mut());
static ORIG_UNAME: AtomicPtr<c_void> = AtomicPtr::new(core::ptr::null_mut());
static ORIG_OPENAT: AtomicPtr<c_void> = AtomicPtr::new(core::ptr::null_mut());
static ORIG_OPENAT64: AtomicPtr<c_void> = AtomicPtr::new(core::ptr::null_mut());
static ORIG_OPENAT_2: AtomicPtr<c_void> = AtomicPtr::new(core::ptr::null_mut());
static ORIG_OPEN: AtomicPtr<c_void> = AtomicPtr::new(core::ptr::null_mut());
static ORIG_OPEN64: AtomicPtr<c_void> = AtomicPtr::new(core::ptr::null_mut());
static ORIG_OPEN_2: AtomicPtr<c_void> = AtomicPtr::new(core::ptr::null_mut());
static ORIG_FOPEN: AtomicPtr<c_void> = AtomicPtr::new(core::ptr::null_mut());
static ORIG_FOPEN64: AtomicPtr<c_void> = AtomicPtr::new(core::ptr::null_mut());
static ORIG_SYSINFO: AtomicPtr<c_void> = AtomicPtr::new(core::ptr::null_mut());
static ORIG_STATFS: AtomicPtr<c_void> = AtomicPtr::new(core::ptr::null_mut());
static ORIG_STATFS64: AtomicPtr<c_void> = AtomicPtr::new(core::ptr::null_mut());
static ORIG_STATVFS: AtomicPtr<c_void> = AtomicPtr::new(core::ptr::null_mut());
static ORIG_STATVFS64: AtomicPtr<c_void> = AtomicPtr::new(core::ptr::null_mut());
static ORIG_DLSYM: AtomicPtr<c_void> = AtomicPtr::new(core::ptr::null_mut());
static ORIG_GL_GET_STRING: AtomicPtr<c_void> = AtomicPtr::new(core::ptr::null_mut());
static ORIG_EGL_GET_PROC_ADDR: AtomicPtr<c_void> = AtomicPtr::new(core::ptr::null_mut());
static ORIG_VK_GET_INSTANCE_PROC_ADDR: AtomicPtr<c_void> = AtomicPtr::new(core::ptr::null_mut());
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

fn contains_vpn_iface_token(line: &[u8], check_last_token: bool) -> bool {
    if check_last_token {
        // `/proc/net/ipv6_route` puts the interface name in the last whitespace-delimited column.
        let end = match line.iter().rposition(|&b| !b.is_ascii_whitespace()) {
            Some(idx) => idx + 1,
            None => return false,
        };
        let trimmed = &line[..end];
        let start = trimmed
            .iter()
            .rposition(|&b| b.is_ascii_whitespace())
            .map(|idx| idx + 1)
            .unwrap_or(0);
        let iface = &trimmed[start..];
        return VPN_IFACE_PREFIXES
            .iter()
            .any(|prefix| iface.starts_with(prefix));
    }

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
        core::ptr::copy_nonoverlapping(bytes.as_ptr(), dst.cast::<u8>(), count);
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
        && matches!(name as u32, GL_VENDOR | GL_RENDERER | GL_VERSION)
    {
        let text = match name as u32 {
            GL_VENDOR => &cfg.gpu_vendor_str,
            GL_RENDERER => &cfg.gpu_renderer_str,
            _ => &cfg.gl_version_str,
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
            return cfg.gpu_vendor.as_ptr().cast::<u8>();
        }
        if name == GL_RENDERER {
            return cfg.gpu_renderer.as_ptr().cast::<u8>();
        }
        if name == GL_VERSION {
            return cfg.gl_version.as_ptr().cast::<u8>();
        }
    }
    let orig_ptr = ORIG_GL_GET_STRING.load(Ordering::Acquire);
    if !orig_ptr.is_null() {
        let orig: unsafe extern "C" fn(u32) -> *const u8 =
            unsafe { core::mem::transmute(orig_ptr) };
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
    // VkPhysicalDeviceProperties:
    // apiVersion (0), driverVersion (4), vendorID (8), deviceID (12), deviceType (16), deviceName[256] (20)
    unsafe {
        (props_ptr.add(8) as *mut u32).write_unaligned(cfg.vulkan_vendor_id);
        (props_ptr.add(12) as *mut u32).write_unaligned(cfg.vulkan_device_id);
        copy_cstr_truncate(props_ptr.add(20) as *mut c_char, 256, &cfg.gpu_renderer_str);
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
        let offset = 2 * core::mem::size_of::<usize>();
        unsafe { patch_vk_physical_device_props((props2 as *mut u8).add(offset)) };
    }
}

unsafe extern "C" fn hooked_vk_get_instance_proc_addr(
    instance: *mut c_void,
    p_name: *const c_char,
) -> *const c_void {
    let orig_ptr = ORIG_VK_GET_INSTANCE_PROC_ADDR.load(Ordering::Acquire);
    let resolved = if !orig_ptr.is_null() {
        let orig: unsafe extern "C" fn(*mut c_void, *const c_char) -> *const c_void =
            unsafe { core::mem::transmute(orig_ptr) };
        unsafe { orig(instance, p_name) }
    } else {
        core::ptr::null()
    };
    if resolved.is_null() || p_name.is_null() {
        return resolved;
    }
    if let Some(cfg) = NATIVE_CFG.get()
        && cfg.spoof_gpu
    {
        if cstr_bytes_eq(p_name, b"vkGetPhysicalDeviceProperties") {
            let _ = ORIG_VK_GET_PROPS.compare_exchange(
                core::ptr::null_mut(),
                resolved as *mut c_void,
                Ordering::Release,
                Ordering::Acquire,
            );
            return hooked_vk_get_physical_device_properties as *const c_void;
        }
        if cstr_bytes_eq(p_name, b"vkGetPhysicalDeviceProperties2")
            || cstr_bytes_eq(p_name, b"vkGetPhysicalDeviceProperties2KHR")
        {
            let _ = ORIG_VK_GET_PROPS2.compare_exchange(
                core::ptr::null_mut(),
                resolved as *mut c_void,
                Ordering::Release,
                Ordering::Acquire,
            );
            return hooked_vk_get_physical_device_properties2 as *const c_void;
        }
    }
    resolved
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
    if let Some(cfg) = NATIVE_CFG.get() {
        let sym_bytes = unsafe { CStr::from_ptr(symbol) }.to_bytes();
        let swap = |atomic: &AtomicPtr<c_void>, hook: *mut c_void| -> *mut c_void {
            let _ = atomic.compare_exchange(
                core::ptr::null_mut(),
                res,
                Ordering::Release,
                Ordering::Acquire,
            );
            hook
        };
        if cfg.spoof_gpu {
            if sym_bytes == b"glGetString" {
                return swap(&ORIG_GL_GET_STRING, hooked_gl_get_string as *mut c_void);
            }
            if sym_bytes == b"eglGetProcAddress" {
                return swap(
                    &ORIG_EGL_GET_PROC_ADDR,
                    hooked_egl_get_proc_address as *mut c_void,
                );
            }
            if sym_bytes == b"vkGetInstanceProcAddr" {
                return swap(
                    &ORIG_VK_GET_INSTANCE_PROC_ADDR,
                    hooked_vk_get_instance_proc_addr as *mut c_void,
                );
            }
            if sym_bytes == b"vkGetPhysicalDeviceProperties" {
                return swap(
                    &ORIG_VK_GET_PROPS,
                    hooked_vk_get_physical_device_properties as *mut c_void,
                );
            }
            if sym_bytes == b"vkGetPhysicalDeviceProperties2"
                || sym_bytes == b"vkGetPhysicalDeviceProperties2KHR"
            {
                return swap(
                    &ORIG_VK_GET_PROPS2,
                    hooked_vk_get_physical_device_properties2 as *mut c_void,
                );
            }
        }
        if cfg.need_vfs {
            match sym_bytes {
                b"openat" => return swap(&ORIG_OPENAT, hooked_openat as *mut c_void),
                b"openat64" => return swap(&ORIG_OPENAT64, hooked_openat64 as *mut c_void),
                b"__openat_2" => return swap(&ORIG_OPENAT_2, hooked_openat_2 as *mut c_void),
                b"open" => return swap(&ORIG_OPEN, hooked_open as *mut c_void),
                b"open64" => return swap(&ORIG_OPEN64, hooked_open64 as *mut c_void),
                b"__open_2" => return swap(&ORIG_OPEN_2, hooked_open_2 as *mut c_void),
                b"fopen" => return swap(&ORIG_FOPEN, hooked_fopen as *mut c_void),
                b"fopen64" => return swap(&ORIG_FOPEN64, hooked_fopen64 as *mut c_void),
                _ => {}
            }
        }
        if cfg.hide_vpn {
            if sym_bytes == b"getifaddrs" {
                return swap(&ORIG_GETIFADDRS, hooked_getifaddrs as *mut c_void);
            }
            if sym_bytes == b"freeifaddrs" {
                return swap(&ORIG_FREEIFADDRS, hooked_freeifaddrs as *mut c_void);
            }
        }
        if cfg.spoof_uname_proc && sym_bytes == b"uname" {
            return swap(&ORIG_UNAME, hooked_uname as *mut c_void);
        }
        if cfg.need_sysinfo && sym_bytes == b"sysinfo" {
            return swap(&ORIG_SYSINFO, hooked_sysinfo as *mut c_void);
        }
        if cfg.need_statfs {
            match sym_bytes {
                b"statfs" => return swap(&ORIG_STATFS, hooked_statfs as *mut c_void),
                b"statfs64" => return swap(&ORIG_STATFS64, hooked_statfs64 as *mut c_void),
                b"statvfs" => return swap(&ORIG_STATVFS, hooked_statvfs as *mut c_void),
                b"statvfs64" => return swap(&ORIG_STATVFS64, hooked_statvfs64 as *mut c_void),
                _ => {}
            }
        }
    }
    res
}

// ── Native Kernel / Sysinfo / Storage Hooks ──────────────────────────────────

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

unsafe extern "C" fn hooked_sysinfo(info: *mut libc::sysinfo) -> c_int {
    let orig_ptr = ORIG_SYSINFO.load(Ordering::Acquire);
    let ret = if !orig_ptr.is_null() {
        let orig: unsafe extern "C" fn(*mut libc::sysinfo) -> c_int =
            unsafe { core::mem::transmute(orig_ptr) };
        unsafe { orig(info) }
    } else {
        unsafe { libc::sysinfo(info) }
    };
    if ret == 0
        && !info.is_null()
        && let Some(cfg) = NATIVE_CFG.get()
    {
        if let Some(ram_gb) = cfg.ram_gb
            && ram_gb > 0
        {
            let total_bytes = u64::from(ram_gb) * 1024 * 1024 * 1024;
            let unit: u64 = if core::mem::size_of::<c_ulong>() < 8 && total_bytes > u32::MAX as u64
            {
                4096
            } else {
                1
            };
            unsafe {
                (*info).mem_unit = unit as c_uint;
                (*info).totalram = (total_bytes / unit) as c_ulong;
                (*info).freeram = ((total_bytes * 35 / 100) / unit) as c_ulong;
                (*info).bufferram = ((total_bytes * 6 / 100) / unit) as c_ulong;
            }
        }
        if let Some((up, _)) = current_spoofed_uptime(cfg) {
            unsafe {
                (*info).uptime = up.min(c_long::MAX as u64) as c_long;
            }
        }
    }
    ret
}

fn is_internal_storage_path(path: *const c_char) -> bool {
    if path.is_null() {
        return false;
    }
    let b = unsafe { CStr::from_ptr(path) }.to_bytes();
    b == b"/data"
        || b.starts_with(b"/data/")
        || b == b"/sdcard"
        || b.starts_with(b"/sdcard/")
        || b.starts_with(b"/storage/emulated")
}

fn scale_storage_blocks(
    storage_gb: u32,
    bsize: u64,
    orig_blocks: u64,
    orig_bfree: u64,
) -> (u64, u64, u64) {
    let target_bytes = u64::from(storage_gb) * 1024 * 1024 * 1024;
    let total = (target_bytes / bsize.max(4096)).max(1);
    let orig_used = orig_blocks.saturating_sub(orig_bfree);
    let used = orig_used.min(total * 60 / 100);
    let free = total.saturating_sub(used);
    (total, free, free)
}

unsafe extern "C" fn hooked_statfs(path: *const c_char, buf: *mut libc::statfs) -> c_int {
    let orig_ptr = ORIG_STATFS.load(Ordering::Acquire);
    let ret = if !orig_ptr.is_null() {
        let orig: unsafe extern "C" fn(*const c_char, *mut libc::statfs) -> c_int =
            unsafe { core::mem::transmute(orig_ptr) };
        unsafe { orig(path, buf) }
    } else {
        unsafe { libc::statfs(path, buf) }
    };
    if ret == 0
        && !buf.is_null()
        && is_internal_storage_path(path)
        && let Some(cfg) = NATIVE_CFG.get()
        && let Some(gb) = cfg.storage_gb
        && gb > 0
    {
        unsafe {
            #[allow(clippy::unnecessary_cast)]
            let bsize = ((*buf).f_bsize as u64).max(4096);
            #[allow(clippy::unnecessary_cast)]
            let (total, free, avail) =
                scale_storage_blocks(gb, bsize, (*buf).f_blocks as u64, (*buf).f_bfree as u64);
            (*buf).f_blocks = total as _;
            (*buf).f_bfree = free as _;
            (*buf).f_bavail = avail as _;
        }
    }
    ret
}

unsafe extern "C" fn hooked_statfs64(path: *const c_char, buf: *mut libc::statfs64) -> c_int {
    let orig_ptr = ORIG_STATFS64.load(Ordering::Acquire);
    let ret = if !orig_ptr.is_null() {
        let orig: unsafe extern "C" fn(*const c_char, *mut libc::statfs64) -> c_int =
            unsafe { core::mem::transmute(orig_ptr) };
        unsafe { orig(path, buf) }
    } else {
        return -1;
    };
    if ret == 0
        && !buf.is_null()
        && is_internal_storage_path(path)
        && let Some(cfg) = NATIVE_CFG.get()
        && let Some(gb) = cfg.storage_gb
        && gb > 0
    {
        unsafe {
            #[allow(clippy::unnecessary_cast)]
            let bsize = ((*buf).f_bsize as u64).max(4096);
            #[allow(clippy::unnecessary_cast)]
            let (total, free, avail) =
                scale_storage_blocks(gb, bsize, (*buf).f_blocks as u64, (*buf).f_bfree as u64);
            (*buf).f_blocks = total as _;
            (*buf).f_bfree = free as _;
            (*buf).f_bavail = avail as _;
        }
    }
    ret
}

unsafe extern "C" fn hooked_statvfs(path: *const c_char, buf: *mut libc::statvfs) -> c_int {
    let orig_ptr = ORIG_STATVFS.load(Ordering::Acquire);
    let ret = if !orig_ptr.is_null() {
        let orig: unsafe extern "C" fn(*const c_char, *mut libc::statvfs) -> c_int =
            unsafe { core::mem::transmute(orig_ptr) };
        unsafe { orig(path, buf) }
    } else {
        unsafe { libc::statvfs(path, buf) }
    };
    if ret == 0
        && !buf.is_null()
        && is_internal_storage_path(path)
        && let Some(cfg) = NATIVE_CFG.get()
        && let Some(gb) = cfg.storage_gb
        && gb > 0
    {
        unsafe {
            #[allow(clippy::unnecessary_cast)]
            let bsize = ((*buf).f_frsize as u64)
                .max((*buf).f_bsize as u64)
                .max(4096);
            #[allow(clippy::unnecessary_cast)]
            let (total, free, avail) =
                scale_storage_blocks(gb, bsize, (*buf).f_blocks as u64, (*buf).f_bfree as u64);
            (*buf).f_blocks = total as _;
            (*buf).f_bfree = free as _;
            (*buf).f_bavail = avail as _;
        }
    }
    ret
}

unsafe extern "C" fn hooked_statvfs64(path: *const c_char, buf: *mut libc::statvfs64) -> c_int {
    let orig_ptr = ORIG_STATVFS64.load(Ordering::Acquire);
    let ret = if !orig_ptr.is_null() {
        let orig: unsafe extern "C" fn(*const c_char, *mut libc::statvfs64) -> c_int =
            unsafe { core::mem::transmute(orig_ptr) };
        unsafe { orig(path, buf) }
    } else {
        return -1;
    };
    if ret == 0
        && !buf.is_null()
        && is_internal_storage_path(path)
        && let Some(cfg) = NATIVE_CFG.get()
        && let Some(gb) = cfg.storage_gb
        && gb > 0
    {
        unsafe {
            #[allow(clippy::unnecessary_cast)]
            let bsize = ((*buf).f_frsize as u64)
                .max((*buf).f_bsize as u64)
                .max(4096);
            #[allow(clippy::unnecessary_cast)]
            let (total, free, avail) =
                scale_storage_blocks(gb, bsize, (*buf).f_blocks as u64, (*buf).f_bfree as u64);
            (*buf).f_blocks = total as _;
            (*buf).f_bfree = free as _;
            (*buf).f_bavail = avail as _;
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
        for (node_addr, next_ptr) in orig_links {
            unsafe {
                (*(node_addr as *mut libc::ifaddrs)).ifa_next = next_ptr as *mut libc::ifaddrs
            };
        }
        return ret;
    }

    if new_head.is_null() {
        for (node_addr, next_ptr) in orig_links {
            unsafe {
                (*(node_addr as *mut libc::ifaddrs)).ifa_next = next_ptr as *mut libc::ifaddrs
            };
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
        if guard.len() > 256 {
            guard.clear();
        }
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
            unsafe {
                (*(node_addr as *mut libc::ifaddrs)).ifa_next = next_ptr as *mut libc::ifaddrs
            };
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

// ── Native `/proc/*` & `/sys/*` VFS Virtualization ───────────────────────────

fn filter_proc_net_lines(raw: &[u8], check_last_token: bool) -> Vec<u8> {
    let mut out = Vec::with_capacity(raw.len());
    for line in raw.split_inclusive(|&b| b == b'\n') {
        if !contains_vpn_iface_token(line, check_last_token) {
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

fn resolve_relative_dirfd(dirfd: c_int, rel_path: &[u8]) -> Option<Vec<u8>> {
    if dirfd < 0 || dirfd == libc::AT_FDCWD || rel_path.is_empty() || rel_path.starts_with(b"/") {
        return None;
    }
    let link_path = format!("/proc/self/fd/{dirfd}\0");
    let mut buf = [0u8; 512];
    let n = unsafe {
        libc::readlink(
            link_path.as_ptr().cast::<c_char>(),
            buf.as_mut_ptr().cast::<c_char>(),
            buf.len(),
        )
    };
    if n <= 0 || (n as usize) >= buf.len() {
        return None;
    }
    let base = &buf[..n as usize];
    if !base.starts_with(b"/proc") && !base.starts_with(b"/sys") {
        return None;
    }
    let mut joined = Vec::with_capacity(base.len() + 1 + rel_path.len());
    joined.extend_from_slice(base);
    if !base.ends_with(b"/") {
        joined.push(b'/');
    }
    let rel_trimmed = rel_path.strip_prefix(b"./").unwrap_or(rel_path);
    joined.extend_from_slice(rel_trimmed);
    Some(joined)
}

fn canonical_proc_net_name(path: &[u8]) -> Option<&'static [u8]> {
    let rest = path.strip_prefix(b"/proc/")?;
    let net_tail = if let Some(t) = rest.strip_prefix(b"net/") {
        t
    } else if let Some(t) = rest.strip_prefix(b"self/net/") {
        t
    } else if let Some(t) = rest.strip_prefix(b"thread-self/net/") {
        t
    } else {
        let slash = rest.iter().position(|&b| b == b'/')?;
        let pid_part = &rest[..slash];
        if pid_part.is_empty() || !pid_part.iter().all(u8::is_ascii_digit) {
            return None;
        }
        rest[slash + 1..].strip_prefix(b"net/")?
    };
    match net_tail {
        b"route" => Some(b"route"),
        b"ipv6_route" => Some(b"ipv6_route"),
        b"dev" => Some(b"dev"),
        _ => None,
    }
}

fn maybe_virtual_fs_fd(
    dirfd: c_int,
    path_bytes: &[u8],
    flags: c_int,
    open_real: impl FnOnce() -> c_int,
) -> Option<c_int> {
    let cfg = NATIVE_CFG.get()?;
    if (flags & libc::O_ACCMODE) != libc::O_RDONLY {
        return None;
    }
    let resolved_buf;
    let effective_path: &[u8] = if path_bytes.starts_with(b"/") {
        path_bytes
    } else if let Some(joined) = resolve_relative_dirfd(dirfd, path_bytes) {
        resolved_buf = joined;
        &resolved_buf
    } else {
        return None;
    };
    if !effective_path.starts_with(b"/proc/") && !effective_path.starts_with(b"/sys/") {
        return None;
    }

    if cfg.spoof_uname_proc {
        if effective_path == b"/proc/cpuinfo" && !cfg.cpuinfo_bytes.is_empty() {
            return sys::memfd_create_bytes(c"", &cfg.cpuinfo_bytes);
        }
        if effective_path == b"/proc/version" {
            return sys::memfd_create_bytes(c"", &cfg.proc_version_bytes);
        }
    }

    if let Some(ref meminfo) = cfg.meminfo_bytes
        && effective_path == b"/proc/meminfo"
    {
        return sys::memfd_create_bytes(c"", meminfo);
    }

    if effective_path == b"/proc/uptime"
        && let Some((up_secs, centis)) = current_spoofed_uptime(cfg)
    {
        let idle_secs = up_secs.saturating_mul(6);
        let idle_centis = (centis.saturating_mul(6)) % 100;
        let line = format!("{up_secs}.{centis:02} {idle_secs}.{idle_centis:02}\n");
        return sys::memfd_create_bytes(c"", line.as_bytes());
    }

    if let Some(ref boot_id) = cfg.boot_id_bytes
        && effective_path == b"/proc/sys/kernel/random/boot_id"
    {
        return sys::memfd_create_bytes(c"", boot_id);
    }

    if let Some(ref mac) = cfg.wifi_mac_bytes
        && matches!(
            effective_path,
            b"/sys/class/net/wlan0/address"
                | b"/sys/class/net/wlan1/address"
                | b"/sys/class/net/eth0/address"
                | b"/sys/class/net/p2p0/address"
        )
    {
        return sys::memfd_create_bytes(c"", mac);
    }

    if cfg.spoof_soc_sys
        && !cfg.soc_nodes.is_empty()
        && let Ok(path_str) = core::str::from_utf8(effective_path)
        && let Some(data) = cfg.soc_nodes.get(path_str)
    {
        return sys::memfd_create_bytes(c"", data);
    }

    if !cfg.battery_nodes.is_empty()
        && let Ok(path_str) = core::str::from_utf8(effective_path)
        && let Some(data) = cfg.battery_nodes.get(path_str)
    {
        return sys::memfd_create_bytes(c"", data);
    }

    if cfg.hide_vpn
        && let Some(net_name) = canonical_proc_net_name(effective_path)
    {
        let real_fd = open_real();
        if real_fd >= 0 {
            let raw = unsafe { read_all_fd(real_fd) };
            unsafe { libc::close(real_fd) };
            let is_ipv6_route = net_name == b"ipv6_route";
            let filtered = filter_proc_net_lines(&raw, is_ipv6_route);
            return sys::memfd_create_bytes(c"", &filtered);
        }
    }
    None
}

unsafe fn openat_impl(
    orig_atomic: &AtomicPtr<c_void>,
    dirfd: c_int,
    pathname: *const c_char,
    flags: c_int,
    mode: c_uint,
) -> c_int {
    let orig_ptr = orig_atomic.load(Ordering::Acquire);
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
    if let Some(vfd) = maybe_virtual_fs_fd(dirfd, bytes, flags, || call_orig(dirfd, pathname, flags, mode))
    {
        return vfd;
    }
    call_orig(dirfd, pathname, flags, mode)
}

unsafe extern "C" fn hooked_openat(
    dirfd: c_int,
    pathname: *const c_char,
    flags: c_int,
    mode: c_uint,
) -> c_int {
    unsafe { openat_impl(&ORIG_OPENAT, dirfd, pathname, flags, mode) }
}

unsafe extern "C" fn hooked_openat64(
    dirfd: c_int,
    pathname: *const c_char,
    flags: c_int,
    mode: c_uint,
) -> c_int {
    unsafe { openat_impl(&ORIG_OPENAT64, dirfd, pathname, flags, mode) }
}

unsafe extern "C" fn hooked_openat_2(dirfd: c_int, pathname: *const c_char, flags: c_int) -> c_int {
    let orig_ptr = ORIG_OPENAT_2.load(Ordering::Acquire);
    let call_orig = |d: c_int, p: *const c_char, f: c_int| -> c_int {
        if !orig_ptr.is_null() {
            let orig: unsafe extern "C" fn(c_int, *const c_char, c_int) -> c_int =
                unsafe { core::mem::transmute(orig_ptr) };
            unsafe { orig(d, p, f) }
        } else {
            unsafe { libc::openat(d, p, f, 0 as c_uint) }
        }
    };

    if pathname.is_null() {
        return call_orig(dirfd, pathname, flags);
    }

    let Some(_guard) = FsGuard::enter() else {
        return call_orig(dirfd, pathname, flags);
    };

    let bytes = unsafe { CStr::from_ptr(pathname) }.to_bytes();
    if let Some(vfd) = maybe_virtual_fs_fd(dirfd, bytes, flags, || call_orig(dirfd, pathname, flags)) {
        return vfd;
    }

    call_orig(dirfd, pathname, flags)
}

unsafe fn open_impl(
    orig_atomic: &AtomicPtr<c_void>,
    pathname: *const c_char,
    flags: c_int,
    mode: c_uint,
) -> c_int {
    let orig_ptr = orig_atomic.load(Ordering::Acquire);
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
    if let Some(vfd) = maybe_virtual_fs_fd(libc::AT_FDCWD, bytes, flags, || call_orig(pathname, flags, mode)) {
        return vfd;
    }
    call_orig(pathname, flags, mode)
}

unsafe extern "C" fn hooked_open(pathname: *const c_char, flags: c_int, mode: c_uint) -> c_int {
    unsafe { open_impl(&ORIG_OPEN, pathname, flags, mode) }
}

unsafe extern "C" fn hooked_open64(pathname: *const c_char, flags: c_int, mode: c_uint) -> c_int {
    unsafe { open_impl(&ORIG_OPEN64, pathname, flags, mode) }
}

unsafe extern "C" fn hooked_open_2(pathname: *const c_char, flags: c_int) -> c_int {
    let orig_ptr = ORIG_OPEN_2.load(Ordering::Acquire);
    let call_orig = |p: *const c_char, f: c_int| -> c_int {
        if !orig_ptr.is_null() {
            let orig: unsafe extern "C" fn(*const c_char, c_int) -> c_int =
                unsafe { core::mem::transmute(orig_ptr) };
            unsafe { orig(p, f) }
        } else {
            unsafe { libc::open(p, f, 0 as c_uint) }
        }
    };

    if pathname.is_null() {
        return call_orig(pathname, flags);
    }

    let Some(_guard) = FsGuard::enter() else {
        return call_orig(pathname, flags);
    };

    let bytes = unsafe { CStr::from_ptr(pathname) }.to_bytes();
    if let Some(vfd) = maybe_virtual_fs_fd(libc::AT_FDCWD, bytes, flags, || call_orig(pathname, flags)) {
        return vfd;
    }

    call_orig(pathname, flags)
}

unsafe fn fopen_impl(
    orig_atomic: &AtomicPtr<c_void>,
    pathname: *const c_char,
    mode: *const c_char,
) -> *mut libc::FILE {
    let orig_ptr = orig_atomic.load(Ordering::Acquire);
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
    if let Some(vfd) = maybe_virtual_fs_fd(libc::AT_FDCWD, bytes, libc::O_RDONLY, || unsafe {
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

unsafe extern "C" fn hooked_fopen(pathname: *const c_char, mode: *const c_char) -> *mut libc::FILE {
    unsafe { fopen_impl(&ORIG_FOPEN, pathname, mode) }
}

unsafe extern "C" fn hooked_fopen64(
    pathname: *const c_char,
    mode: *const c_char,
) -> *mut libc::FILE {
    unsafe { fopen_impl(&ORIG_FOPEN64, pathname, mode) }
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
    #[allow(clippy::unnecessary_cast)]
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
        36.. => "6.12.23-android16-11-g8c4e91f2a301",
        35 => "6.6.30-android15-10-g3e1a9d4f2b88",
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
        "#1 SMP PREEMPT Thu Jan 1 00:00:00 UTC 2025".to_string()
    };

    (final_rel, final_ver)
}

fn build_cpuinfo(merged: &MergedAppConfig) -> Vec<u8> {
    let hw_override = field_str(&merged.hardware).or_else(|| field_str(&merged.soc_model));
    let Some(hw) = hw_override else {
        // Leave real /proc/cpuinfo intact when no hardware/SoC identity is configured.
        return Vec::new();
    };
    if let Ok(real) = std::fs::read_to_string("/proc/cpuinfo") {
        let mut out = String::with_capacity(real.len() + 64);
        let mut replaced_hw = false;
        for line in real.lines() {
            if line.starts_with("Hardware\t:") || line.starts_with("Hardware:") {
                out.push_str(&format!("Hardware\t: {hw}\n"));
                replaced_hw = true;
            } else {
                out.push_str(line);
                out.push('\n');
            }
        }
        if !replaced_hw {
            out.push_str(&format!("Hardware\t: {hw}\n"));
        }
        return out.into_bytes();
    }
    let cores = unsafe { libc::sysconf(libc::_SC_NPROCESSORS_ONLN) }.clamp(1, 16) as usize;
    let mut out = String::with_capacity(1024);
    for idx in 0..cores {
        #[cfg(target_arch = "arm")]
        {
            out.push_str(&format!(
                "processor\t: {idx}\nmodel name\t: ARMv7 Processor rev 1 (v7l)\nBogoMIPS\t: 38.40\nFeatures\t: half thumb fastmult vfp edsp neon vfpv3 tls vfpv4 idiva idivt vfpd32 lpae\nCPU implementer\t: 0x41\nCPU architecture: 7\nCPU variant\t: 0x1\nCPU part\t: 0xd05\nCPU revision\t: 1\n\n"
            ));
        }
        #[cfg(not(target_arch = "arm"))]
        {
            out.push_str(&format!(
                "processor\t: {idx}\nBogoMIPS\t: 38.40\nFeatures\t: fp asimd evtstrm aes pmull sha1 sha2 crc32 atomics fphp asimdhp\nCPU implementer\t: 0x41\nCPU architecture: 8\nCPU variant\t: 0x1\nCPU part\t: 0xd40\nCPU revision\t: 1\n\n"
            ));
        }
    }
    out.push_str(&format!("Hardware\t: {hw}\n"));
    out.into_bytes()
}

fn build_meminfo(ram_gb: u32) -> Vec<u8> {
    let total_kb = u64::from(ram_gb) * 1024 * 1024;
    let free_kb = total_kb * 18 / 100;
    let avail_kb = total_kb * 44 / 100;
    let buffers_kb = total_kb * 3 / 100;
    let cached_kb = total_kb * 22 / 100;
    let active_kb = total_kb * 28 / 100;
    let inactive_kb = total_kb * 19 / 100;
    let swap_total_kb = if ram_gb >= 12 {
        4 * 1024 * 1024
    } else {
        2 * 1024 * 1024
    };
    format!(
        "MemTotal:       {total_kb:8} kB\n\
         MemFree:        {free_kb:8} kB\n\
         MemAvailable:   {avail_kb:8} kB\n\
         Buffers:        {buffers_kb:8} kB\n\
         Cached:         {cached_kb:8} kB\n\
         SwapCached:            0 kB\n\
         Active:         {active_kb:8} kB\n\
         Inactive:       {inactive_kb:8} kB\n\
         SwapTotal:      {swap_total_kb:8} kB\n\
         SwapFree:       {swap_total_kb:8} kB\n"
    )
    .into_bytes()
}

fn build_soc_nodes(merged: &MergedAppConfig, gpu_renderer: &str) -> HashMap<&'static str, Vec<u8>> {
    let mut map = HashMap::new();
    let Some(soc_model) = field_str(&merged.soc_model).or_else(|| field_str(&merged.soc_platform))
    else {
        // Avoid inventing a mismatched SM8650 / Qualcomm identity when no SoC is configured.
        return map;
    };
    let soc_lower = soc_model.to_ascii_lowercase();
    let brand_lower = field_str(&merged.brand).unwrap_or("").to_ascii_lowercase();
    let meta = if soc_lower.contains("tensor")
        || soc_lower.contains("zuma")
        || soc_lower.contains("laguna")
        || brand_lower == "google"
    {
        Some(("Google Tensor", "Google", "530"))
    } else if soc_lower.contains("6991")
        || soc_lower.contains("dimensity")
        || soc_lower.starts_with("mt")
    {
        Some(("Dimensity", "MediaTek", "6991"))
    } else if soc_lower.contains("exynos") || soc_lower.starts_with("s5e") {
        Some(("Exynos", "Samsung", "9945"))
    } else if soc_lower.contains("sm")
        || soc_lower.contains("snapdragon")
        || soc_lower.contains("pineapple")
        || soc_lower.contains("kalama")
        || soc_lower.contains("taro")
        || soc_lower.contains("sun")
        || soc_lower.contains("canoe")
    {
        let id = if soc_lower.contains("8850") || soc_lower.contains("canoe") {
            "688"
        } else if soc_lower.contains("8750") || soc_lower.contains("sun") {
            "652"
        } else {
            "603"
        };
        Some(("Snapdragon", "Qualcomm", id))
    } else {
        None
    };

    if let Some((family, vendor, soc_id)) = meta {
        map.insert(
            "/sys/devices/soc0/family",
            format!("{family}\n").into_bytes(),
        );
        map.insert(
            "/sys/devices/soc0/soc_id",
            format!("{soc_id}\n").into_bytes(),
        );
        map.insert(
            "/sys/devices/soc0/vendor",
            format!("{vendor}\n").into_bytes(),
        );
    }
    let seed = format!(
        "{}|{}|{}|soc0",
        merged.brand.as_deref().unwrap_or(""),
        merged.model.as_deref().unwrap_or(""),
        soc_model
    );
    let serial_num = resolve_generator_tokens("${RANDOM_HEX:10}", &seed);

    map.insert(
        "/sys/devices/soc0/machine",
        format!("{soc_model}\n").into_bytes(),
    );
    map.insert(
        "/sys/devices/soc0/chip_name",
        format!("{soc_model}\n").into_bytes(),
    );
    if !gpu_renderer.is_empty() {
        map.insert(
            "/sys/devices/soc0/gpu",
            format!("{gpu_renderer}\n").into_bytes(),
        );
    }
    map.insert(
        "/sys/devices/soc0/serial_number",
        format!("0x{serial_num}\n").into_bytes(),
    );
    map
}

fn build_battery_nodes(battery_mah: u32) -> HashMap<&'static str, Vec<u8>> {
    let mut map = HashMap::new();
    let uah = u64::from(battery_mah) * 1000;
    let charge_full = uah * 98 / 100;
    let uwh = u64::from(battery_mah) * 3870;
    map.insert(
        "/sys/class/power_supply/battery/charge_full_design",
        format!("{uah}\n").into_bytes(),
    );
    map.insert(
        "/sys/class/power_supply/battery/charge_full",
        format!("{charge_full}\n").into_bytes(),
    );
    map.insert(
        "/sys/class/power_supply/battery/energy_full_design",
        format!("{uwh}\n").into_bytes(),
    );
    map.insert(
        "/sys/class/power_supply/battery/cycle_count",
        b"14\n".to_vec(),
    );
    map.insert("/sys/class/power_supply/battery/health", b"Good\n".to_vec());
    map.insert(
        "/sys/class/power_supply/battery/technology",
        b"Li-ion\n".to_vec(),
    );
    map.insert(
        "/sys/class/power_supply/battery/model_name",
        b"Li-ion-Battery\n".to_vec(),
    );
    map.insert(
        "/sys/class/power_supply/battery/voltage_max_design",
        b"4450000\n".to_vec(),
    );
    map
}

fn preload_origin_symbols() {
    let map: [(&CStr, &AtomicPtr<c_void>); 22] = [
        (c"getifaddrs", &ORIG_GETIFADDRS),
        (c"freeifaddrs", &ORIG_FREEIFADDRS),
        (c"uname", &ORIG_UNAME),
        (c"openat", &ORIG_OPENAT),
        (c"openat64", &ORIG_OPENAT64),
        (c"__openat_2", &ORIG_OPENAT_2),
        (c"open", &ORIG_OPEN),
        (c"open64", &ORIG_OPEN64),
        (c"__open_2", &ORIG_OPEN_2),
        (c"fopen", &ORIG_FOPEN),
        (c"fopen64", &ORIG_FOPEN64),
        (c"sysinfo", &ORIG_SYSINFO),
        (c"statfs", &ORIG_STATFS),
        (c"statfs64", &ORIG_STATFS64),
        (c"statvfs", &ORIG_STATVFS),
        (c"statvfs64", &ORIG_STATVFS64),
        (c"dlsym", &ORIG_DLSYM),
        (c"eglGetProcAddress", &ORIG_EGL_GET_PROC_ADDR),
        (c"vkGetInstanceProcAddr", &ORIG_VK_GET_INSTANCE_PROC_ADDR),
        (c"glGetString", &ORIG_GL_GET_STRING),
        (c"vkGetPhysicalDeviceProperties", &ORIG_VK_GET_PROPS),
        (c"vkGetPhysicalDeviceProperties2", &ORIG_VK_GET_PROPS2),
    ];
    for (sym, atomic) in map {
        if atomic.load(Ordering::Acquire).is_null()
            && let Some(ptr) = unsafe { sys::dlsym_default(sym) }
        {
            atomic.store(ptr, Ordering::Release);
        }
    }
}

/// Installs native PLT + JNI GLES20 hooks for Browser Shield, GPU/Vulkan, RAM/Storage,
/// Battery, SoC/CPU/MAC sysfs, boot_id/uptime, and VPN hiding.
pub fn install_native_hooks(
    api: &mut ZygiskApi<V4>,
    env: &EnvUnowned,
    merged: &MergedAppConfig,
) -> bool {
    if !merged.needs_native_hook() {
        return false;
    }

    let has_soc =
        field_str(&merged.soc_model).is_some() || field_str(&merged.soc_platform).is_some();
    let spoof_gpu = merged.browser_spoof
        || has_soc
        || field_str(&merged.gpu_vendor).is_some()
        || field_str(&merged.gpu_renderer).is_some()
        || field_str(&merged.gl_version).is_some()
        || field_str(&merged.vulkan_vendor_id).is_some()
        || field_str(&merged.vulkan_device_id).is_some();

    let gpu = merged.effective_gpu_details();
    let gpu_vendor = CString::new(gpu.vendor.as_str()).unwrap_or_else(|_| c"Qualcomm".into());
    let gpu_renderer =
        CString::new(gpu.renderer.as_str()).unwrap_or_else(|_| c"Adreno (TM) 750".into());
    let gl_version =
        CString::new(gpu.gl_version.as_str()).unwrap_or_else(|_| c"OpenGL ES 3.2 V@0762.0".into());

    let (uname_release, uname_version) = build_uname_strings(merged);
    let sdk = merged.sdk_int.and_then(NumberSetting::value).unwrap_or(34);
    let default_clang = match sdk {
        36.. => "19.0.0",
        35 => "18.0.0",
        _ => "17.0.2",
    };
    let clang_ver = std::fs::read_to_string("/proc/version")
        .ok()
        .and_then(|pv| {
            let start = pv.find("clang version ")? + "clang version ".len();
            let token = pv[start..].split(|c: char| !c.is_ascii_digit() && c != '.').next()?;
            (!token.is_empty()).then(|| token.to_string())
        })
        .unwrap_or_else(|| default_clang.to_string());
    let proc_version_bytes = format!(
        "Linux version {uname_release} (build-user@build-host) (Android clang version {clang_ver}) {uname_version}\n"
    )
    .into_bytes();
    let cpuinfo_bytes = build_cpuinfo(merged);

    let ram_gb = merged.ram_gb.filter(|&r| r > 0);
    let storage_gb = merged.storage_gb.filter(|&s| s > 0);
    let battery_mah = merged.battery_mah.filter(|&b| b > 0);
    let uptime_base_secs = merged.uptime_secs.filter(|&u| u > 0);
    let uptime_install_mono_ns = monotonic_now_ns();

    let meminfo_bytes = ram_gb.map(build_meminfo);
    let boot_id_bytes = merged
        .effective_boot_id()
        .map(|b| format!("{b}\n").into_bytes());
    let wifi_mac_bytes = merged
        .effective_wifi_mac()
        .map(|m| format!("{m}\n").into_bytes());
    let spoof_soc_sys = has_soc;
    let spoof_uname_proc = merged.browser_spoof || has_soc;
    let soc_nodes = if spoof_soc_sys {
        build_soc_nodes(merged, &gpu.renderer)
    } else {
        HashMap::new()
    };
    let battery_nodes = battery_mah.map(build_battery_nodes).unwrap_or_default();

    let need_vfs = spoof_uname_proc
        || merged.hide_vpn
        || meminfo_bytes.is_some()
        || uptime_base_secs.is_some()
        || boot_id_bytes.is_some()
        || wifi_mac_bytes.is_some()
        || !soc_nodes.is_empty()
        || !battery_nodes.is_empty();

    let need_sysinfo = ram_gb.is_some() || uptime_base_secs.is_some();
    let need_statfs = storage_gb.is_some();

    let cfg = NativeConfig {
        hide_vpn: merged.hide_vpn,
        spoof_gpu,
        spoof_uname_proc,
        spoof_soc_sys,
        need_vfs,
        need_sysinfo,
        need_statfs,
        gpu_vendor,
        gpu_renderer,
        gl_version,
        gpu_vendor_str: gpu.vendor.clone(),
        gpu_renderer_str: gpu.renderer.clone(),
        gl_version_str: gpu.gl_version.clone(),
        vulkan_vendor_id: gpu.vulkan_vendor_id,
        vulkan_device_id: gpu.vulkan_device_id,
        uname_release: uname_release.clone(),
        uname_version,
        cpuinfo_bytes,
        proc_version_bytes,
        ram_gb,
        storage_gb,
        uptime_base_secs,
        uptime_install_mono_ns,
        meminfo_bytes,
        boot_id_bytes,
        wifi_mac_bytes,
        soc_nodes,
        battery_nodes,
    };
    let _ = NATIVE_CFG.set(cfg);
    preload_origin_symbols();

    // 1) Hook Java android.opengl.GLES20.glGetString(I) if GPU spoofing enabled
    let mut gles_hooked = false;
    if spoof_gpu {
        let mut gles_present = false;
        let mut env_probe = unsafe { EnvUnowned::from_raw(env.as_raw()) };
        env_probe
            .with_env(|jenv| -> Result<(), jni::errors::Error> {
                if jenv.find_class(jni_str!("android/opengl/GLES20")).is_ok() {
                    gles_present = true;
                } else {
                    jenv.exception_clear();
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
                gles_hooked = true;
            }
        }
    }

    // 2) Register PLT hooks on mapped shared libraries in /proc/self/maps
    let plt_hooked = register_plt_hooks_for_unseen(api);

    let any_installed = gles_hooked || plt_hooked > 0;
    if any_installed {
        info!(
            "Installed native shield (hide_vpn={}, browser_spoof={}, gles={}, plt={plt_hooked}, gpu='{} / {}', uname='{uname_release}', ram={ram_gb:?}GB, storage={storage_gb:?}GB, bat={battery_mah:?}mAh)",
            merged.hide_vpn, merged.browser_spoof, gles_hooked, gpu.vendor, gpu.renderer
        );
    } else {
        warn!(
            "native_hook: no GLES or PLT hooks succeeded; module will not stay resident for native shield"
        );
    }
    any_installed
}

/// Re-scans `/proc/self/maps` during `post_app_specialize` to PLT-hook libraries
/// mapped between `pre_app_specialize` and `post_app_specialize`.
pub fn refresh_late_plt_hooks(api: &mut ZygiskApi<V4>) {
    if NATIVE_CFG.get().is_some() {
        let extra = register_plt_hooks_for_unseen(api);
        if extra > 0 {
            debug!("native_hook late PLT pass hooked {extra} additional symbols");
        }
    }
}

fn register_plt_hooks_for_unseen(api: &mut ZygiskApi<V4>) -> usize {
    let Some(cfg) = NATIVE_CFG.get() else {
        return 0;
    };
    let Ok(maps_text) = std::fs::read_to_string(procmaps::SELF_MAPS) else {
        warn!("native_hook: unable to read /proc/self/maps for PLT registration");
        return 0;
    };
    let self_addr = install_native_hooks as *const () as usize;
    let parsed: Vec<procmaps::Region<'_>> = procmaps::regions(&maps_text).collect();
    let self_file = parsed.iter().copied().find(|r| r.contains(self_addr));

    let seen_lock = SEEN_PLT_FILES.get_or_init(|| Mutex::new(HashSet::new()));
    let mut seen_guard = seen_lock
        .lock()
        .unwrap_or_else(|poisoned| poisoned.into_inner());
    let mut newly_added = 0usize;

    // Heap-boxed slots keep stable addresses across Vec growth and drop cleanly after commit.
    let mut slots: Vec<(&'static AtomicPtr<c_void>, *const (), Box<*const ()>)> = Vec::new();
    let hook_dlsym = cfg.hide_vpn
        || cfg.need_vfs
        || cfg.spoof_uname_proc
        || cfg.need_sysinfo
        || cfg.need_statfs
        || cfg.spoof_gpu;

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
        if !seen_guard.insert((dev, region.inode)) {
            continue;
        }
        newly_added += 1;

        let dev_t_val = dev as _;
        let ino_t_val = region.inode as _;

        if hook_dlsym {
            let mut slot = Box::new(core::ptr::null::<()>());
            unsafe {
                api.plt_hook_register(
                    dev_t_val,
                    ino_t_val,
                    c"dlsym",
                    hooked_dlsym as *const (),
                    slot.as_mut(),
                );
            }
            slots.push((&ORIG_DLSYM, hooked_dlsym as *const (), slot));
        }

        if cfg.hide_vpn {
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
                let mut slot = Box::new(core::ptr::null::<()>());
                unsafe {
                    api.plt_hook_register(dev_t_val, ino_t_val, sym, hook_fn, slot.as_mut());
                }
                slots.push((atomic, hook_fn, slot));
            }
        }

        if cfg.need_vfs {
            for (sym, atomic, hook_fn) in [
                (c"openat", &ORIG_OPENAT, hooked_openat as *const ()),
                (c"openat64", &ORIG_OPENAT64, hooked_openat64 as *const ()),
                (c"__openat_2", &ORIG_OPENAT_2, hooked_openat_2 as *const ()),
                (c"open", &ORIG_OPEN, hooked_open as *const ()),
                (c"open64", &ORIG_OPEN64, hooked_open64 as *const ()),
                (c"__open_2", &ORIG_OPEN_2, hooked_open_2 as *const ()),
                (c"fopen", &ORIG_FOPEN, hooked_fopen as *const ()),
                (c"fopen64", &ORIG_FOPEN64, hooked_fopen64 as *const ()),
            ] {
                let mut slot = Box::new(core::ptr::null::<()>());
                unsafe {
                    api.plt_hook_register(dev_t_val, ino_t_val, sym, hook_fn, slot.as_mut());
                }
                slots.push((atomic, hook_fn, slot));
            }
        }

        if cfg.spoof_uname_proc {
            let mut slot = Box::new(core::ptr::null::<()>());
            unsafe {
                api.plt_hook_register(
                    dev_t_val,
                    ino_t_val,
                    c"uname",
                    hooked_uname as *const (),
                    slot.as_mut(),
                );
            }
            slots.push((&ORIG_UNAME, hooked_uname as *const (), slot));
        }

        if cfg.need_sysinfo {
            let mut slot = Box::new(core::ptr::null::<()>());
            unsafe {
                api.plt_hook_register(
                    dev_t_val,
                    ino_t_val,
                    c"sysinfo",
                    hooked_sysinfo as *const (),
                    slot.as_mut(),
                );
            }
            slots.push((&ORIG_SYSINFO, hooked_sysinfo as *const (), slot));
        }

        if cfg.need_statfs {
            for (sym, atomic, hook_fn) in [
                (c"statfs", &ORIG_STATFS, hooked_statfs as *const ()),
                (c"statfs64", &ORIG_STATFS64, hooked_statfs64 as *const ()),
                (c"statvfs", &ORIG_STATVFS, hooked_statvfs as *const ()),
                (c"statvfs64", &ORIG_STATVFS64, hooked_statvfs64 as *const ()),
            ] {
                let mut slot = Box::new(core::ptr::null::<()>());
                unsafe {
                    api.plt_hook_register(dev_t_val, ino_t_val, sym, hook_fn, slot.as_mut());
                }
                slots.push((atomic, hook_fn, slot));
            }
        }

        if cfg.spoof_gpu {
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
                    c"vkGetInstanceProcAddr",
                    &ORIG_VK_GET_INSTANCE_PROC_ADDR,
                    hooked_vk_get_instance_proc_addr as *const (),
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
            ] {
                let mut slot = Box::new(core::ptr::null::<()>());
                unsafe {
                    api.plt_hook_register(dev_t_val, ino_t_val, sym, hook_fn, slot.as_mut());
                }
                slots.push((atomic, hook_fn, slot));
            }
        }
    }

    drop(seen_guard);
    if slots.is_empty() {
        return 0;
    }

    let mut plt_hooked = 0usize;
    if let Err(err) = api.plt_hook_commit() {
        warn!("native_hook plt_hook_commit failed: {err:?}");
    } else {
        for (atomic, hook_fn, slot) in slots {
            let orig = *slot;
            if !orig.is_null() && orig != hook_fn {
                plt_hooked += 1;
                let _ = atomic.compare_exchange(
                    core::ptr::null_mut(),
                    orig as *mut c_void,
                    Ordering::Release,
                    Ordering::Acquire,
                );
            }
        }
        debug!(
            "native_hook PLT committed ({plt_hooked} symbols across {newly_added} mapped libraries)"
        );
    }
    plt_hooked
}
