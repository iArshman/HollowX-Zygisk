// SPDX-License-Identifier: GPL-3.0-or-later
// HollowX System Syscall & Bionic ABI Helpers

use std::ffi::{CStr, CString, c_char, c_int, c_long, c_uint, c_void};

pub(crate) type FnSystemPropertyFind = unsafe extern "C" fn(*const c_char) -> *const c_void;

const RTLD_DEFAULT: *mut c_void = std::ptr::null_mut();

unsafe extern "C" {
    fn dlsym(handle: *mut c_void, symbol: *const c_char) -> *mut c_void;
    fn kill(pid: c_int, sig: c_int) -> c_int;
    fn syscall(number: c_long, ...) -> c_long;
    fn localtime_r(timer: *const libc::time_t, result: *mut Tm) -> *mut Tm;
    fn setenv(name: *const c_char, value: *const c_char, overwrite: c_int) -> c_int;
    fn tzset();
}

pub(crate) unsafe fn dlsym_default(name: &CStr) -> Option<*mut c_void> {
    let sym = unsafe { dlsym(RTLD_DEFAULT, name.as_ptr()) };
    if sym.is_null() { None } else { Some(sym) }
}

pub(crate) fn system_property_find() -> Option<FnSystemPropertyFind> {
    let sym = unsafe { dlsym_default(c"__system_property_find") }?;
    Some(unsafe { std::mem::transmute::<*mut c_void, FnSystemPropertyFind>(sym) })
}

pub(crate) fn process_exists(pid: u32) -> bool {
    if pid == 0 {
        return false;
    }
    unsafe { kill(pid as c_int, 0) == 0 }
}

#[cfg(any(target_arch = "aarch64", target_arch = "x86_64", target_arch = "riscv64"))]
const SYS_PIDFD_OPEN: c_long = 434;
#[cfg(any(target_arch = "arm", target_arch = "x86"))]
const SYS_PIDFD_OPEN: c_long = 434;

pub(crate) fn pidfd_open(pid: u32) -> std::io::Result<std::os::fd::OwnedFd> {
    use std::os::fd::{FromRawFd, OwnedFd};

    let fd: c_long = unsafe { syscall(SYS_PIDFD_OPEN, pid as c_int, 0 as c_uint) };
    if fd < 0 {
        return Err(std::io::Error::last_os_error());
    }
    Ok(unsafe { OwnedFd::from_raw_fd(fd as std::os::fd::RawFd) })
}

#[cfg(target_arch = "aarch64")]
const SYS_MEMFD_CREATE: c_long = 279;
#[cfg(target_arch = "arm")]
const SYS_MEMFD_CREATE: c_long = 385;
#[cfg(target_arch = "x86_64")]
const SYS_MEMFD_CREATE: c_long = 319;
#[cfg(target_arch = "x86")]
const SYS_MEMFD_CREATE: c_long = 356;

const MFD_CLOEXEC: c_uint = 0x0001;

pub(crate) fn memfd_create_bytes(name: &CStr, data: &[u8]) -> Option<c_int> {
    let fd = unsafe { syscall(SYS_MEMFD_CREATE, name.as_ptr(), MFD_CLOEXEC) } as c_int;
    if fd < 0 {
        return None;
    }
    let mut written = 0usize;
    while written < data.len() {
        let ptr = data[written..].as_ptr().cast::<c_void>();
        let rem = data.len() - written;
        let n = unsafe { libc::write(fd, ptr, rem) };
        if n <= 0 {
            unsafe { libc::close(fd) };
            return None;
        }
        written += n as usize;
    }
    unsafe { libc::lseek(fd, 0, libc::SEEK_SET) };
    Some(fd)
}

#[cfg(any(target_arch = "aarch64", target_arch = "riscv64"))]
const SYS_MREMAP: c_long = 216;
#[cfg(any(target_arch = "arm", target_arch = "x86"))]
const SYS_MREMAP: c_long = 163;
#[cfg(target_arch = "x86_64")]
const SYS_MREMAP: c_long = 25;

pub(crate) const MREMAP_MAYMOVE: c_int = 1;
pub(crate) const MREMAP_FIXED: c_int = 2;

pub(crate) unsafe fn mremap_fixed(
    old_addr: *mut c_void,
    old_size: usize,
    new_size: usize,
    new_addr: *mut c_void,
) -> *mut c_void {
    let ret = unsafe {
        syscall(
            SYS_MREMAP,
            old_addr,
            old_size,
            new_size,
            (MREMAP_MAYMOVE | MREMAP_FIXED) as c_long,
            new_addr,
        )
    };
    ret as usize as *mut c_void
}

pub(crate) fn setenv_tz(tz: &str) {
    if let Ok(c_tz) = CString::new(tz) {
        unsafe {
            setenv(c"TZ".as_ptr(), c_tz.as_ptr(), 1);
            tzset();
        }
    }
}

#[repr(C)]
pub(crate) struct Tm {
    pub sec: c_int,
    pub min: c_int,
    pub hour: c_int,
    pub mday: c_int,
    pub mon: c_int,
    pub year: c_int,
    pub wday: c_int,
    pub yday: c_int,
    pub isdst: c_int,
    pub gmtoff: c_long,
    pub zone: *const c_char,
}

impl Default for Tm {
    fn default() -> Self {
        Self {
            sec: 0,
            min: 0,
            hour: 0,
            mday: 0,
            mon: 0,
            year: 0,
            wday: 0,
            yday: 0,
            isdst: 0,
            gmtoff: 0,
            zone: std::ptr::null(),
        }
    }
}

pub(crate) fn local_time(unix_secs: i64) -> Option<Tm> {
    let mut tm = Tm::default();
    let t = unix_secs as libc::time_t;
    let ok = !unsafe { localtime_r(&t, &mut tm) }.is_null();
    ok.then_some(tm)
}

pub(crate) fn format_local_offset(tm: &Tm) -> String {
    let offset = tm.gmtoff;
    let sign = if offset < 0 { '-' } else { '+' };
    let abs = offset.unsigned_abs();
    format!(
        "{:04}-{:02}-{:02} {:02}:{:02}:{:02} {}{:02}:{:02}",
        tm.year + 1900,
        tm.mon + 1,
        tm.mday,
        tm.hour,
        tm.min,
        tm.sec,
        sign,
        abs / 3600,
        (abs % 3600) / 60
    )
}
