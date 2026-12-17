// SPDX-License-Identifier: GPL-3.0-or-later
// HollowX Resident Module Stealth & Maps Anonymization

use std::ffi::c_void;

use log::{debug, info};

use crate::{procmaps, sys};

const PR_SET_VMA: libc::c_int = 0x5356_4d41;
const PR_SET_VMA_ANON_NAME: libc::c_ulong = 0;

#[derive(Clone, Copy)]
struct OwnedRegion {
    start: usize,
    end: usize,
    perms: [u8; 4],
    offset: u64,
}

/// Anonymizes file-backed memory segments of our resident `.so` and erases its ELF magic
/// bytes after `post_app_specialize` finishes so `/proc/self/maps` and memory scans
/// cannot attribute hooks to `hollowx` / `libzygisk.so`.
pub fn hide_resident_module() {
    let self_addr = hide_resident_module as *const () as usize;
    let Ok(maps_text) = std::fs::read_to_string(procmaps::SELF_MAPS) else {
        return;
    };

    let parsed: Vec<procmaps::Region<'_>> = procmaps::regions(&maps_text).collect();
    let Some(self_region) = parsed.iter().copied().find(|r| r.contains(self_addr)) else {
        return;
    };
    if self_region.inode == 0 {
        return;
    }

    let targets: Vec<OwnedRegion> = parsed
        .iter()
        .filter(|r| r.same_file(&self_region) && r.perms[3] == b'p')
        .map(|r| OwnedRegion {
            start: r.start,
            end: r.end,
            perms: r.perms,
            offset: r.offset,
        })
        .collect();

    if targets.is_empty() {
        return;
    }

    let page_size = unsafe { libc::sysconf(libc::_SC_PAGESIZE) }.max(4096) as usize;
    let mut anonymized = 0usize;

    for region in &targets {
        let size = region.end.saturating_sub(region.start);
        if size == 0 {
            continue;
        }

        let readable = region.perms[0] == b'r';
        let writable = region.perms[1] == b'w';
        let executable = region.perms[2] == b'x';

        let mut target_prot = 0;
        if readable {
            target_prot |= libc::PROT_READ;
        }
        if writable {
            target_prot |= libc::PROT_WRITE;
        }
        if executable {
            target_prot |= libc::PROT_EXEC;
        }

        // For non-readable guard pages, swap cleanly to anonymous PROT_NONE
        if !readable && !writable && !executable {
            let tmp = unsafe {
                libc::mmap(
                    core::ptr::null_mut(),
                    size,
                    libc::PROT_NONE,
                    libc::MAP_PRIVATE | libc::MAP_ANONYMOUS,
                    -1,
                    0,
                )
            };
            if tmp != libc::MAP_FAILED {
                unsafe {
                    libc::prctl(
                        PR_SET_VMA,
                        PR_SET_VMA_ANON_NAME,
                        tmp as libc::c_ulong,
                        size as libc::c_ulong,
                        c"linker_alloc".as_ptr(),
                    );
                }
                let remapped = unsafe {
                    sys::mremap_fixed(tmp, size, size, region.start as *mut c_void)
                };
                if remapped == libc::MAP_FAILED || remapped != region.start as *mut c_void {
                    unsafe { libc::munmap(tmp, size) };
                } else {
                    anonymized += 1;
                }
            }
            continue;
        }

        let tmp = unsafe {
            libc::mmap(
                core::ptr::null_mut(),
                size,
                libc::PROT_READ | libc::PROT_WRITE,
                libc::MAP_PRIVATE | libc::MAP_ANONYMOUS,
                -1,
                0,
            )
        };
        if tmp == libc::MAP_FAILED {
            continue;
        }

        if readable {
            unsafe {
                core::ptr::copy_nonoverlapping(region.start as *const u8, tmp as *mut u8, size);
            }
            // Erase ELF magic on the mapped header page to foil raw memory ELF scanners
            if region.offset == 0 && size >= 4 {
                let magic = unsafe { core::slice::from_raw_parts_mut(tmp as *mut u8, 4) };
                if magic == b"\x7fELF" {
                    magic.fill(0);
                }
            }
        }

        unsafe {
            libc::prctl(
                PR_SET_VMA,
                PR_SET_VMA_ANON_NAME,
                tmp as libc::c_ulong,
                size as libc::c_ulong,
                c"linker_alloc".as_ptr(),
            );
        }

        // SELinux untrusted_app may forbid execmem on anonymous pages; never force on EACCES
        if unsafe { libc::mprotect(tmp, size, target_prot) } != 0 {
            unsafe { libc::munmap(tmp, size) };
            // Still try to scrub ELF magic in-place on first readable non-exec/exec page
            if region.offset == 0 && readable && size >= page_size {
                let first4 = unsafe { core::slice::from_raw_parts(region.start as *const u8, 4) };
                if first4 == b"\x7fELF"
                    && unsafe {
                        libc::mprotect(
                            region.start as *mut c_void,
                            page_size,
                            libc::PROT_READ | libc::PROT_WRITE,
                        )
                    } == 0
                {
                    unsafe {
                        core::ptr::write_bytes(region.start as *mut u8, 0, 4);
                        libc::mprotect(region.start as *mut c_void, page_size, target_prot);
                    }
                }
            }
            debug!(
                "Stealth mprotect skipped for {:#x}-{:#x} (SELinux/execmem)",
                region.start, region.end
            );
            continue;
        }

        let remapped = unsafe {
            sys::mremap_fixed(tmp, size, size, region.start as *mut c_void)
        };
        if remapped == libc::MAP_FAILED || remapped != region.start as *mut c_void {
            unsafe { libc::munmap(tmp, size) };
        } else {
            anonymized += 1;
        }
    }

    info!(
        "Resident module stealth applied: {anonymized}/{} segments anonymized",
        targets.len()
    );
}
