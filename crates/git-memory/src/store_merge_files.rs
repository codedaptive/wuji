use crate::store::Store;
use std::{collections::BTreeSet, path::PathBuf};
use wuji_types::{GitError, MergeTreeOutcome, Oid};

impl Store {
    pub(crate) fn merge_files(
        &mut self, base: Option<&Oid>, ours: &Oid, theirs: &Oid,
    ) -> Result<MergeTreeOutcome, GitError> {
        let original = base.map(|id| self.entries(id)).transpose()?.unwrap_or_default();
        let mut merged = self.entries(ours)?;
        let incoming = self.entries(theirs)?;
        let mut files = Vec::new();
        for path in original.keys().chain(incoming.keys()).collect::<BTreeSet<_>>() {
            let before = original.get(path);
            let after = incoming.get(path);
            let current = merged.get(path);
            if before == after || current == after {
                continue;
            }
            if current != before {
                files.push(PathBuf::from(path));
            } else if let Some(entry) = after {
                merged.insert(path.clone(), entry.clone());
            } else {
                merged.remove(path);
            }
        }
        let tree = self.tree_of_entries(&merged.into_iter().collect::<Vec<_>>())?;
        Ok(if files.is_empty() {
            MergeTreeOutcome::Clean(tree)
        } else {
            MergeTreeOutcome::Conflicted { tree, files }
        })
    }
}
