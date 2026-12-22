use crate::store::Store;
use std::collections::HashSet;
use wuji_types::{GitError, Oid};

impl Store {
    pub(crate) fn history(&self, tip: &Oid, first_only: bool) -> Result<Vec<Oid>, GitError> {
        let mut seen = HashSet::new();
        let mut ordered = Vec::new();
        let mut pending = vec![(tip, false)];
        while let Some((id, expanded)) = pending.pop() {
            if expanded {
                ordered.push(id.clone());
                continue;
            }
            if !seen.insert(id) {
                continue;
            }
            let parents = &self.commit_info(id).map_err(|error| GitError {
                code: Some(128), ..error
            })?.parents;
            pending.push((id, true));
            let count = if first_only { 1 } else { parents.len() };
            pending.extend(parents.iter().take(count).rev().map(|parent| (parent, false)));
        }
        Ok(ordered)
    }
}
