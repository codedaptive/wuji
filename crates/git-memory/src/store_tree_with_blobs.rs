use crate::store::Store;
use std::{collections::BTreeSet, path::Path};
use wuji_types::{GitError, Oid, TreeEntryKind};

impl Store {
    pub(crate) fn tree_with_blobs(&mut self, base: &Oid, blobs: &[(String, Oid)]) -> Result<Oid, GitError> {
        let mut seen = BTreeSet::new();
        if let Some((path, _)) = blobs.iter().find(|(path, _)| !seen.insert(path)) {
            return Err(GitError::refusal(vec![], format!("{path}: given more than once")));
        }
        let mut entries = self.entries(base)?;
        for (path, blob) in blobs {
            let held = match entries.get(path) {
                Some((kind, _)) => Some(*kind),
                None => self.entry(base, Path::new(path)).ok().flatten().map(|(kind, _)| kind),
            };
            match held {
                Some(kind @ (TreeEntryKind::File | TreeEntryKind::ExecutableFile)) => {
                    entries.insert(path.clone(), (kind, blob.clone()));
                }
                Some(kind) => {
                    return Err(GitError::refusal(
                        vec![], format!("{path}: the base tree holds a {kind:?}, not a file"),
                    ));
                }
                None => return Err(GitError::refusal(vec![], format!("{path}: absent from the base tree"))),
            }
        }
        self.tree_of_entries(&entries.into_iter().collect::<Vec<_>>())
    }
}
