use std::ffi::OsStr;
use std::fs;
use std::io::{self, ErrorKind};
use std::path::{Path, PathBuf};

use super::{copy_tree, is_link, Entry};

const NOT_MACOS: &str = "clonefile(2) is macOS only; nothing copied";

pub(crate) struct DirFd(PathBuf);

impl DirFd {
    pub(crate) const NO_CLONE: Option<&'static str> = if cfg!(windows) { None } else { Some(NOT_MACOS) };

    pub(crate) fn open(path: &Path) -> io::Result<DirFd> {
        fs::metadata(path).map(|_| DirFd(path.to_path_buf()))
    }

    pub(crate) fn entry(&self, name: &OsStr) -> Entry {
        let path = self.0.join(name);
        match fs::symlink_metadata(&path) {
            Ok(meta) if is_link(&meta) => Entry::Symlink,
            Ok(meta) if meta.is_dir() => Entry::Dir(DirFd(path)),
            Ok(_) => Entry::File(DirFd(path)),
            Err(e) if e.kind() == ErrorKind::NotFound => Entry::Missing,
            Err(e) => Entry::Unseen(e.to_string()),
        }
    }

    pub(crate) fn make_dir(&self, name: &OsStr) -> Result<(), String> {
        if let Some(why) = Self::NO_CLONE {
            return Err(why.to_string());
        }
        match fs::create_dir(self.0.join(name)) {
            Err(e) if e.kind() != ErrorKind::AlreadyExists => Err(e.to_string()),
            _ => Ok(()),
        }
    }

    pub(crate) fn try_clone(&self) -> Result<DirFd, String> {
        Ok(DirFd(self.0.clone()))
    }

    pub(crate) fn readable(&self) -> Result<DirFd, String> {
        Ok(DirFd(self.0.clone()))
    }

    pub(crate) fn clone_into(&self, target: &DirFd, name: &OsStr) -> Result<(), String> {
        if let Some(why) = Self::NO_CLONE {
            return Err(why.to_string());
        }
        copy_tree(&self.0, &target.0.join(name))
    }
}
