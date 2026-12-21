use crate::store::Store;
use std::collections::HashSet;
use wuji_types::{GitError, Oid};

impl Store {
    pub(crate) fn common_ancestor(&self, a: &Oid, b: &Oid) -> Result<Option<Oid>, GitError> {
        let ancestors: HashSet<_> = self.history(a, false)?.into_iter().collect();
        Ok(self.history(b, false)?.into_iter().rev().find(|id| ancestors.contains(id)))
    }
}
