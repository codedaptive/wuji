use crate::store::Store;
use std::{collections::BTreeSet, path::Path};
use wuji_types::GitError;

impl Store {
    pub(crate) fn tracked_files(&self, folder: &Path) -> Result<BTreeSet<String>, GitError> {
        match &self.folder(folder)?.index {
            Some(tree) => Ok(self.entries(tree)?.into_keys().collect()),
            None => Ok(BTreeSet::new()),
        }
    }
}
