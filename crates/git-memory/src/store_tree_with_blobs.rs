use crate::store::Store;
use std::collections::BTreeSet;
use wuji_types::{GitError, Oid};

impl Store {
    pub(crate) fn tree_with_blobs(&mut self, base: &Oid, blobs: &[(String, Oid)]) -> Result<Oid, GitError> {
        let mut files = self.files(base)?;
        let mut seen = BTreeSet::new();
        for (path, blob) in blobs {
            if !seen.insert(path) {
                return Err(GitError::refusal(vec![], format!("{path}: given more than once")));
            }
            let Some(id) = files.get_mut(path) else {
                return Err(GitError::refusal(vec![], format!("not a base file: {path}")));
            };
            *id = blob.clone();
        }
        self.tree_of_files(&files.into_iter().collect::<Vec<_>>())
    }
}
