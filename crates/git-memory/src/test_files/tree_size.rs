use super::guards::Guards;
use std::io::{self, ErrorKind};
use std::path::Path;
use wuji_types::{measure_entry, measure_entry_error, FsEntryKind, TreeSize};

impl Guards<'_> {
    pub(super) fn tree_size(&self, path: &Path, skip: &[&str]) -> io::Result<TreeSize> {
        if self.beneath_unreadable(path) {
            return Err(measure_entry_error(path, ErrorKind::PermissionDenied.into()));
        }
        let included = |key: &Path| key.starts_with(path) && !skip.iter().any(|dir| key.starts_with(path.join(dir)));
        if let Some(key) = self.unreadable.iter().find(|key| included(key)) {
            return Err(measure_entry_error(key, ErrorKind::PermissionDenied.into()));
        }
        let mut size = TreeSize { bytes: 0, newest: None };
        for (key, data) in self.files.iter().filter(|(key, _)| included(key)) {
            size = measure_entry(size, FsEntryKind::File, u64::try_from(data.len()).unwrap(), self.stamps.get(key).copied());
        }
        for (key, target) in self.links.iter().filter(|(key, _)| included(key)) {
            size = measure_entry(
                size,
                FsEntryKind::Link,
                u64::try_from(target.as_os_str().len()).unwrap(),
                self.stamps.get(key).copied(),
            );
        }
        for key in self.dirs.iter().filter(|key| key.as_path() != path && included(key)) {
            size = measure_entry(size, FsEntryKind::Folder, 0, self.stamps.get(key).copied());
        }
        Ok(size)
    }
}
