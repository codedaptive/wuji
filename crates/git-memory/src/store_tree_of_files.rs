use crate::store::Store;
use wuji_types::{GitError, Oid, TreeEntryKind};

impl Store {
    pub(crate) fn tree_of_files(&mut self, files: &[(String, Oid)]) -> Result<Oid, GitError> {
        self.tree_of_entries(&files.iter()
            .map(|(path, id)| (path.clone(), (TreeEntryKind::File, id.clone())))
            .collect::<Vec<_>>())
    }
}
