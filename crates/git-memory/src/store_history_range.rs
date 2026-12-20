use crate::store::Store;
use std::collections::HashSet;
use wuji_types::{GitError, Oid};

impl Store {
    pub(crate) fn history_range(&self, base: &Oid, tip: &Oid, first_only: bool) -> Result<Vec<Oid>, GitError> {
        let excluded: HashSet<_> = self.history(base, false)?.into_iter().collect();
        let mut range = self.history(tip, first_only)?;
        range.retain(|id| !excluded.contains(id));
        Ok(range)
    }
}
