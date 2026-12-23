use crate::store::Store;
use std::path::Path;
use wuji_types::{IndexTreeError, Oid};

impl Store {
    pub(crate) fn index_tree(&mut self, folder: &Path) -> Result<Oid, IndexTreeError> {
        let state = self.folder(folder).map_err(IndexTreeError::Git)?;
        if !state.unmerged.is_empty() {
            return Err(IndexTreeError::Unmerged {
                paths: state.unmerged.iter().map(Into::into).collect(),
            });
        }
        match &state.index {
            Some(tree) => Ok(tree.clone()),
            None => self.tree_of_files(&[]).map_err(IndexTreeError::Git),
        }
    }
}
