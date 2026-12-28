//! What each system does in its own way: free space, and marking received files.

use std::path::Path;

use anyhow::{Result, ensure};

use crate::fatal;

/// Never fill a disk to the last byte with something large.
const SPARE: u64 = 100_000_000;

/// Make sure that this much more fits. If the system does not tell, writing will.
pub(crate) fn ensure_room(folder: &Path, needed: u64) -> Result<()> {
    let fits = |free: u64| needed.checked_add(needed.min(SPARE)).is_some_and(|all| all <= free);
    ensure!(needed == 0 || free_space(folder).is_none_or(fits), fatal("not enough free space"));
    Ok(())
}

#[cfg(unix)]
fn free_space(folder: &Path) -> Option<u64> {
    let disk = rustix::fs::statvfs(folder).ok()?;
    disk.f_bavail.checked_mul(disk.f_frsize)
}

#[cfg(windows)]
fn free_space(folder: &Path) -> Option<u64> {
    use std::os::windows::ffi::OsStrExt;
    let folder: Vec<u16> = folder.as_os_str().encode_wide().chain([0]).collect();
    let mut free = 0;
    // SAFETY: the path ends with a zero, and the unused results may be null.
    let ok = unsafe {
        windows_sys::Win32::Storage::FileSystem::GetDiskFreeSpaceExW(
            folder.as_ptr(), &mut free, std::ptr::null_mut(), std::ptr::null_mut(),
        )
    };
    (ok != 0).then_some(free)
}

/// Tell the system that this file or folder came from elsewhere, as browsers do,
/// so that it warns before opening a program. Some disks cannot keep the mark.
#[cfg(any(target_os = "macos", windows))]
pub(crate) fn mark_received(path: &Path) {
    let Ok(meta) = std::fs::symlink_metadata(path) else { return };
    if meta.is_dir() {
        for entry in std::fs::read_dir(path).into_iter().flatten().flatten() {
            mark_received(&entry.path());
        }
    }
    #[cfg(target_os = "macos")]
    {
        let now = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH);
        let mark = format!("0081;{:08x};Hopdrop;", now.unwrap_or_default().as_secs());
        let flags = rustix::fs::XattrFlags::empty();
        let _ = rustix::fs::setxattr(path, "com.apple.quarantine", mark.as_bytes(), flags);
    }
    #[cfg(windows)]
    if meta.is_file() {
        let mut stream = path.as_os_str().to_owned();
        stream.push(":Zone.Identifier");
        let _ = std::fs::write(stream, "[ZoneTransfer]\r\nZoneId=3\r\n");
    }
}

#[cfg(not(any(target_os = "macos", windows)))]
pub(crate) fn mark_received(_: &Path) {}
