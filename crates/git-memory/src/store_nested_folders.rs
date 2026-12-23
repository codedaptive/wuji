use crate::store::Store;
use std::path::{Path, MAIN_SEPARATOR};

impl Store {
    pub(crate) fn nested_folders(&self, folder: &Path) -> Vec<String> {
        self.folders.keys().filter_map(|path| path.strip_prefix(folder).ok())
            .filter(|path| !path.as_os_str().is_empty())
            .map(|path| path.to_string_lossy().replace(MAIN_SEPARATOR, "/"))
            .collect()
    }
}
