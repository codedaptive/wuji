use crate::merge_store::MergeStore;
use crate::union_tables::union_tables;
use crate::{GitError, MergeRules, MergeTreeOutcome, Oid};

impl MergeRules {
    pub(crate) fn apply(
        &self,
        git: &impl MergeStore,
        base: Option<&Oid>,
        ours: &Oid,
        theirs: &Oid,
        outcome: MergeTreeOutcome,
    ) -> Result<MergeTreeOutcome, GitError> {
        let MergeTreeOutcome::Conflicted { tree, files } = outcome else {
            return Ok(outcome);
        };
        if self.union_tables.is_empty() {
            return Ok(MergeTreeOutcome::Conflicted { tree, files });
        }
        let mut base = base.cloned();
        let mut blobs = Vec::new();
        let mut remaining = Vec::new();
        for path in files {
            let file = crate::path_text(&path)?;
            let Some(name) = self.union_tables.get(&file) else {
                remaining.push(path);
                continue;
            };
            if base.is_none() {
                base = git.merge_base(ours, theirs)?;
            }
            let Some(base) = &base else {
                remaining.push(path);
                continue;
            };
            let Some([original, a, b]) = git.table_inputs(&path, base, ours, theirs, &tree)? else {
                remaining.push(path);
                continue;
            };
            match union_tables(name, &original, &a, &b) {
                Ok(text) => blobs.push((file, git.write_blob(text.as_bytes())?)),
                Err(why) => {
                    self.diagnostics.lock().unwrap().insert(format!("{file}: {why}"));
                    remaining.push(path);
                }
            }
        }
        let tree = if blobs.is_empty() { tree } else { git.tree_with_blobs(&tree, &blobs)? };
        Ok(if remaining.is_empty() {
            MergeTreeOutcome::Clean(tree)
        } else {
            MergeTreeOutcome::Conflicted { tree, files: remaining }
        })
    }
}
