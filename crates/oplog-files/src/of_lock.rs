use std::path::Path;
use crate::{Files, LockFolder};

impl Files {
    pub fn of_lock(lock_file: &Path) -> Self {
        let folder = lock_file.parent().unwrap_or(Path::new(""));
        Self {
            locks: LockFolder(folder.to_path_buf()),
            old_folder: None,
            ..Self::at(folder.parent().and_then(Path::parent).unwrap_or(Path::new("")))
        }
    }
}
