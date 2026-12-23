use crate::store::Store;
use std::path::Path;
use wuji_types::{GitError, Oid};

impl Store {
    pub(crate) fn set_index(&mut self, folder: &Path, tree: &Oid) -> Result<(), GitError> {
        self.folder_mut(folder)?.index = Some(self.tree_of(tree)?);
        Ok(())
    }
}
