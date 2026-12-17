//! Apply repository rules at the common merge_tree boundary. Keep unresolved paths intact for callers
//! that write pause records or resolve them. Clones share diagnostics only within the command that owns them.

use crate::union_tables::union_tables;
use crate::{Git, GitError, MergeTreeOutcome, Oid, TreeEntryKind};
use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;
use std::sync::{Arc, Mutex};

#[derive(Clone, Debug, Default)]
pub struct MergeRules {
    pub union_tables: BTreeMap<String, String>,
    diagnostics: Arc<Mutex<BTreeSet<String>>>,
}

impl PartialEq for MergeRules {
    fn eq(&self, other: &Self) -> bool {
        self.union_tables == other.union_tables
    }
}
impl Eq for MergeRules {}

impl Git {
    pub fn with_merge_rules(mut self, rules: MergeRules) -> Self {
        self.merge = rules;
        self
    }
}

impl MergeRules {
    pub fn diagnostics(&self) -> Vec<String> {
        self.diagnostics.lock().unwrap().iter().cloned().collect()
    }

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

pub(crate) trait MergeStore {
    fn merge_base(&self, ours: &Oid, theirs: &Oid) -> Result<Option<Oid>, GitError>;
    fn table_inputs(
        &self,
        path: &Path,
        base: &Oid,
        ours: &Oid,
        theirs: &Oid,
        tree: &Oid,
    ) -> Result<Option<[Vec<u8>; 3]>, GitError>;
    fn write_blob(&self, bytes: &[u8]) -> Result<Oid, GitError>;
    fn tree_with_blobs(&self, tree: &Oid, blobs: &[(String, Oid)]) -> Result<Oid, GitError>;
}

impl MergeStore for Git {
    fn merge_base(&self, ours: &Oid, theirs: &Oid) -> Result<Option<Oid>, GitError> {
        Git::merge_base(self, ours, theirs)
    }

    fn write_blob(&self, bytes: &[u8]) -> Result<Oid, GitError> {
        Git::write_blob(self, bytes)
    }

    fn tree_with_blobs(&self, tree: &Oid, blobs: &[(String, Oid)]) -> Result<Oid, GitError> {
        Git::tree_with_blobs(self, tree, blobs)
    }

    // Leave structural conflicts (deletions, type changes, renames, modes) to the normal conflict path.
    fn table_inputs(
        &self,
        path: &Path,
        base: &Oid,
        ours: &Oid,
        theirs: &Oid,
        tree: &Oid,
    ) -> Result<Option<[Vec<u8>; 3]>, GitError> {
        let kind = self.tree_entry_kind(ours, path)?;
        if !matches!(kind, Some(TreeEntryKind::File | TreeEntryKind::ExecutableFile))
            || self.tree_entry_kind(theirs, path)? != kind
            || self.tree_entry_kind(tree, path)? != kind
            || !matches!(
                self.tree_entry_kind(base, path)?,
                None | Some(TreeEntryKind::File | TreeEntryKind::ExecutableFile)
            )
        {
            return Ok(None);
        }
        let (Some(a), Some(b)) = (self.tree_entry_typed(ours, path)?, self.tree_entry_typed(theirs, path)?) else {
            return Ok(None);
        };
        let mut ids = vec![a, b];
        ids.extend(self.tree_entry_typed(base, path)?);
        let bytes = self.object_bytes(&ids)?;
        if bytes.len() != ids.len() {
            return Ok(None);
        }
        let mut bytes = bytes.into_iter();
        let (Some(a), Some(b)) = (bytes.next(), bytes.next()) else { return Ok(None) };
        Ok(Some([bytes.next().unwrap_or_default(), a, b]))
    }
}

#[cfg(test)]
#[path = "merge_rules_tests.rs"]
mod tests;
