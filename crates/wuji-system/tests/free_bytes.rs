// codechi:test zit
mod support;

use wuji_api::FileSystem;

#[test]
fn free_bytes_reports_space_on_the_folders_volume() {
    let owner = support::Owner::fresh();
    assert!(owner.system.free_bytes(&owner.root).unwrap() > 0);
    assert!(owner.system.free_bytes(&owner.root.join("missing")).is_err());
}

#[test]
fn free_bytes_refuses_a_nul_in_the_path() {
    let owner = support::Owner::fresh();
    let error = owner.system.free_bytes(&owner.root.join("a\0b")).unwrap_err();
    assert_eq!(error.kind(), std::io::ErrorKind::InvalidInput);
}

#[cfg(target_os = "macos")]
#[test]
fn free_bytes_is_at_least_what_statvfs_leaves_on_macos() {
    let owner = support::Owner::fresh();
    let free = owner.system.free_bytes(&owner.root).unwrap();
    let blocks = statvfs_bytes(&owner.root);
    assert!(free >= blocks, "free_bytes {free} is below statvfs's {blocks}");
}

#[cfg(all(unix, not(target_os = "macos")))]
#[test]
fn free_bytes_equals_statvfs_on_linux() {
    let owner = support::Owner::fresh();
    let free = owner.system.free_bytes(&owner.root).unwrap();
    assert_eq!(free, statvfs_bytes(&owner.root));
}

#[cfg(windows)]
#[test]
fn free_bytes_is_what_the_caller_may_write_on_windows() {
    use std::os::windows::ffi::OsStrExt;
    use windows_sys::Win32::Storage::FileSystem::GetDiskFreeSpaceExW;

    let owner = support::Owner::fresh();
    let free = owner.system.free_bytes(&owner.root).unwrap();
    let mut wide: Vec<u16> = owner.root.as_os_str().encode_wide().collect();
    wide.push(0);
    let (mut caller, mut total, mut total_free) = (0u64, 0u64, 0u64);
    // SAFETY: `wide` is a NUL-terminated UTF-16 string that outlives the call, and the three figures are live u64s the
    // call writes.
    let ok = unsafe { GetDiskFreeSpaceExW(wide.as_ptr(), &mut caller, &mut total, &mut total_free) };
    assert_ne!(ok, 0, "GetDiskFreeSpaceExW: {}", std::io::Error::last_os_error());
    assert_eq!(free, caller, "of {total} bytes, {total_free} free");
}

#[cfg(unix)]
#[allow(clippy::useless_conversion)]
fn statvfs_bytes(path: &std::path::Path) -> u64 {
    use std::os::unix::ffi::OsStrExt;

    let c_path = std::ffi::CString::new(path.as_os_str().as_bytes()).unwrap();
    let mut stat = std::mem::MaybeUninit::<libc::statvfs>::zeroed();
    // SAFETY: `c_path` is a NUL-terminated string that outlives the call, and `stat` is writable memory the size of a
    // statvfs.
    let answer = unsafe { libc::statvfs(c_path.as_ptr(), stat.as_mut_ptr()) };
    assert_eq!(answer, 0, "statvfs: {}", std::io::Error::last_os_error());
    // SAFETY: every field started as zero, which is a valid statvfs, and an answer of 0 means the call filled it in.
    let stat = unsafe { stat.assume_init() };
    u64::from(stat.f_bavail).saturating_mul(u64::from(stat.f_frsize))
}
