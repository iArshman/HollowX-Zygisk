// SPDX-License-Identifier: GPL-3.0-or-later
// HollowX Resident Module Stealth (Crash-Safe Memory Hygiene)

use std::ffi::c_void;

use log::debug;

use crate::procmaps;

/// Applies safe memory hygiene (`MADV_DONTDUMP`) to our resident `.so` segments after
/// `post_app_specialize` finishes.
///
/// NOTE: We deliberately do NOT self-remap live `.text` / `.data` / `.bss` pages via
/// `mremap(MREMAP_FIXED)` — overwriting executing code without icache invalidation or
/// moving `.data` pages holding Rust `Mutex`/`OnceLock` futexes causes undefined behavior,
/// and SELinux `untrusted_app` denies anonymous `PROT_EXEC` (`execmem`). Non-resident
/// processes already unload cleanly via `ZygiskOption::DlCloseModuleLibrary`, while
/// resident processes rely on Zygisk's `ForceDenylistUnmount` and loader hiding.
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

    let mut marked = 0usize;
    let mut total = 0usize;

    for region in parsed
        .iter()
        .filter(|r| r.same_file(&self_region) && r.perms[3] == b'p')
    {
        let size = region.end.saturating_sub(region.start);
        if size == 0 {
            continue;
        }
        total += 1;
        if unsafe { libc::madvise(region.start as *mut c_void, size, libc::MADV_DONTDUMP) } == 0 {
            marked += 1;
        }
    }

    debug!("Resident module stealth applied: {marked}/{total} segments marked MADV_DONTDUMP");
}
