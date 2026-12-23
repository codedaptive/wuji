use crate::store::Store;
use std::path::Path;
use wuji_types::{IndexTreeError, Oid};

impl Store {
    pub(crate) fn index_tree(&mut self, folder: &Path) -> Result<Oid, IndexTreeError> {
        match &self.folder(folder).map_err(IndexTreeError::Git)?.index {
            Some(tree) => Ok(tree.clone()),
            None => self.tree_of_files(&[]).map_err(IndexTreeError::Git),
        }
    }
}
