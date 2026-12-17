use crate::{history_changes::history_changes, store::Store};
use std::path::PathBuf;
use wuji_types::{GitError, MergeTreeOutcome, Oid};

impl Store {
    pub(crate) fn merge_files(
        &mut self, base: Option<&Oid>, ours: &Oid, theirs: &Oid,
    ) -> Result<MergeTreeOutcome, GitError> {
        let original = base.map(|id| self.files(id)).transpose()?.unwrap_or_default();
        let mut merged = self.files(ours)?;
        let incoming = self.files(theirs)?;
        let mut files = Vec::new();
        for (path, before, after) in history_changes(&original, &incoming) {
            let current = merged.get(path);
            if current == after {
                continue;
            }
            if current != before {
                files.push(PathBuf::from(path));
            } else if let Some(id) = after {
                merged.insert(path.clone(), id.clone());
            } else {
                merged.remove(path);
            }
        }
        let tree = self.tree_of_files(&merged.into_iter().collect::<Vec<_>>())?;
        Ok(if files.is_empty() {
            MergeTreeOutcome::Clean(tree)
        } else {
            MergeTreeOutcome::Conflicted { tree, files }
        })
    }
}
