use crate::store::Store;
use std::path::Path;
use wuji_types::{GitError, NestedPin};

impl Store {
    pub(crate) fn nested_pins(&self, folder: &Path) -> Result<Vec<NestedPin>, GitError> {
        let mut pins = self.folder(folder)?.pins.clone();
        pins.sort_by(|a, b| {
            a.path.as_os_str().as_encoded_bytes().cmp(b.path.as_os_str().as_encoded_bytes())
        });
        Ok(pins)
    }
}
