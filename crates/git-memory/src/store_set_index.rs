use crate::store::Store;
use std::path::Path;
use wuji_types::{GitError, Oid};

impl Store {
    pub(crate) fn set_index(&mut self, folder: &Path, tree: &Oid) -> Result<(), GitError> {
        let tree = self.tree_of(tree)?;
        let state = self.folder_mut(folder)?;
        state.index = Some(tree);
        state.unmerged.clear();
        Ok(())
    }
}
