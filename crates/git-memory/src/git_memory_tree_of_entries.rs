use crate::GitMemory;
use wuji_types::{GitError, Oid, TreeEntryKind};

impl GitMemory {
    pub fn tree_of_entries(&self, entries: &[(String, TreeEntryKind, Oid)]) -> Result<Oid, GitError> {
        self.lock().tree_of_entries(&entries.iter()
            .map(|(path, kind, id)| (path.clone(), (*kind, id.clone())))
            .collect::<Vec<_>>())
    }
}
