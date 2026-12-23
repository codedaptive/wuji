use crate::store::Store;
use std::path::Path;
use wuji_types::{GitError, NestedPin};

impl Store {
    pub(crate) fn nested_pins(&self, folder: &Path) -> Result<Vec<NestedPin>, GitError> {
        self.folder(folder)?;
        Ok(vec![])
    }
}
