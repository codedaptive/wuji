use crate::store::Store;
use std::collections::BTreeMap;
use wuji_types::{GitError, Oid};

impl Store {
    pub(crate) fn files(&self, tree: &Oid) -> Result<BTreeMap<String, Oid>, GitError> {
        Ok(self.entries(tree)?.into_iter().map(|(path, (_, id))| (path, id)).collect())
    }
}
