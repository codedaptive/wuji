use std::ffi::{c_int, CStr, CString, OsStr};
use std::io;
use std::os::fd::{AsRawFd, FromRawFd, OwnedFd};
use std::os::unix::{ffi::OsStrExt, fs::OpenOptionsExt};
use std::path::Path;

use super::Entry;
use wuji_types::clonefile_refused;

mod sys {
    use std::ffi::{c_char, c_int};

    pub(super) const O_RDONLY: c_int = 0;
    pub(super) const O_NONBLOCK: c_int = 0x4;
    pub(super) const O_NOFOLLOW: c_int = 0x100;
    pub(super) const O_DIRECTORY: c_int = 0x10_0000;
    pub(super) const O_CLOEXEC: c_int = 0x100_0000;
    pub(super) const AT_SYMLINK_NOFOLLOW: c_int = 0x20;
    pub(super) const O_SEARCH: c_int = 0x4000_0000 | O_DIRECTORY;
    pub(super) const F_OK: c_int = 0;
    pub(super) const ENOENT: i32 = 2;
    pub(super) const EEXIST: i32 = 17;
    pub(super) const ENOTDIR: i32 = 20;
    pub(super) const ELOOP: i32 = 62;

    extern "C" {
        pub(super) fn openat(fd: c_int, path: *const c_char, oflag: c_int, ...) -> c_int;
        pub(super) fn faccessat(fd: c_int, path: *const c_char, mode: c_int, flag: c_int) -> c_int;
        pub(super) fn mkdirat(fd: c_int, path: *const c_char, mode: u16) -> c_int;
        pub(super) fn fclonefileat(src_fd: c_int, dst_dirfd: c_int, dst: *const c_char, flags: u32) -> c_int;
    }
}

pub(crate) struct DirFd(OwnedFd);

impl DirFd {
    pub(crate) const NO_CLONE: Option<&'static str> = None;

    pub(crate) fn open(path: &Path) -> io::Result<DirFd> {
        std::fs::OpenOptions::new().read(true).custom_flags(sys::O_SEARCH).open(path).map(|file| DirFd(file.into()))
    }

    pub(crate) fn entry(&self, name: &OsStr) -> Entry {
        let Ok(c_name) = CString::new(name.as_bytes()) else {
            return Entry::Missing;
        };
        let error = match self.open_at(&c_name, sys::O_SEARCH) {
            Ok(fd) => return Entry::Dir(DirFd(fd)),
            Err(error) => error,
        };
        match error.raw_os_error() {
            Some(sys::ELOOP) => Entry::Symlink,
            Some(sys::ENOENT) => Entry::Missing,
            Some(sys::ENOTDIR) => match self.open_at(&c_name, sys::O_RDONLY | sys::O_NONBLOCK) {
                Ok(fd) => Entry::File(DirFd(fd)),
                Err(again) if again.raw_os_error() == Some(sys::ELOOP) => Entry::Symlink,
                Err(again) => Entry::Unreadable(again.to_string()),
            },
            _ => {
                // SAFETY: `c_name` is a valid NUL-terminated string that outlives the call, the descriptor is open
                // while `self` lives, and faccessat only reads the string.
                let seen = unsafe {
                    sys::faccessat(self.0.as_raw_fd(), c_name.as_ptr(), sys::F_OK, sys::AT_SYMLINK_NOFOLLOW)
                };
                match seen {
                    0 => Entry::Other(error.to_string()),
                    _ => Entry::Unseen(io::Error::last_os_error().to_string()),
                }
            }
        }
    }

    pub(crate) fn make_dir(&self, name: &OsStr) -> Result<(), String> {
        let c_name = c_name(name)?;
        // SAFETY: `c_name` is a valid NUL-terminated string that outlives the call, the descriptor is open while
        // `self` lives, and mkdirat only reads the string.
        if unsafe { sys::mkdirat(self.0.as_raw_fd(), c_name.as_ptr(), 0o777) } == 0 {
            return Ok(());
        }
        let error = io::Error::last_os_error();
        match error.raw_os_error() {
            Some(sys::EEXIST) => Ok(()),
            _ => Err(error.to_string()),
        }
    }

    pub(crate) fn try_clone(&self) -> Result<DirFd, String> {
        self.0.try_clone().map(DirFd).map_err(|e| e.to_string())
    }

    pub(crate) fn readable(&self) -> Result<DirFd, String> {
        self.open_at(c".", sys::O_RDONLY | sys::O_DIRECTORY).map(DirFd).map_err(|e| e.to_string())
    }

    pub(crate) fn clone_into(&self, target: &DirFd, name: &OsStr) -> Result<(), String> {
        let c_name = c_name(name).map_err(|why| format!("{why}; nothing copied"))?;
        // SAFETY: `c_name` is a valid NUL-terminated string that outlives the call, both descriptors are open while
        // `self` and `target` live, and fclonefileat only reads the string.
        let status = unsafe { sys::fclonefileat(self.0.as_raw_fd(), target.0.as_raw_fd(), c_name.as_ptr(), 0) };
        if status != 0 {
            return Err(clonefile_refused(io::Error::last_os_error()));
        }
        Ok(())
    }

    fn open_at(&self, name: &CStr, flags: c_int) -> io::Result<OwnedFd> {
        let oflag = sys::O_NOFOLLOW | sys::O_CLOEXEC | flags;
        // SAFETY: `name` is a valid NUL-terminated string that outlives the call, the descriptor is open while `self`
        // lives, and openat only reads the string; no mode is passed, which openat reads only with O_CREAT.
        let fd = unsafe { sys::openat(self.0.as_raw_fd(), name.as_ptr(), oflag) };
        if fd < 0 {
            return Err(io::Error::last_os_error());
        }
        // SAFETY: openat returned a new descriptor that nothing else owns, so the OwnedFd may close it.
        Ok(unsafe { OwnedFd::from_raw_fd(fd) })
    }
}

fn c_name(name: &OsStr) -> Result<CString, String> {
    CString::new(name.as_bytes()).map_err(|_| format!("\"{}\" holds a NUL byte", Path::new(name).display()))
}
