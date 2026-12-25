use crate::git_merge_base::git_merge_base;
use crate::git_object_bytes::git_object_bytes;
use crate::git_tree_entry_kind::git_tree_entry_kind;
use crate::git_tree_entry_typed::git_tree_entry_typed;
use crate::git_tree_with_blobs::git_tree_with_blobs;
use crate::git_write_blob::git_write_blob;
use crate::merge_store::MergeStore;
use crate::Git;
use std::path::Path;
use wuji_types::{GitError, Oid, TreeEntryKind};

impl MergeStore for Git {
    fn merge_base(&self, ours: &Oid, theirs: &Oid) -> Result<Option<Oid>, GitError> {
        git_merge_base(self, ours, theirs)
    }

    fn write_blob(&self, bytes: &[u8]) -> Result<Oid, GitError> {
        git_write_blob(self, bytes)
    }

    fn tree_with_blobs(&self, tree: &Oid, blobs: &[(String, Oid)]) -> Result<Oid, GitError> {
        git_tree_with_blobs(self, tree, blobs)
    }

    fn table_inputs(
        &self,
        path: &Path,
        base: &Oid,
        ours: &Oid,
        theirs: &Oid,
        tree: &Oid,
    ) -> Result<Option<[Vec<u8>; 3]>, GitError> {
        let kind = git_tree_entry_kind(self, ours, path)?;
        if !matches!(kind, Some(TreeEntryKind::File | TreeEntryKind::ExecutableFile))
            || git_tree_entry_kind(self, theirs, path)? != kind
            || git_tree_entry_kind(self, tree, path)? != kind
            || !matches!(
                git_tree_entry_kind(self, base, path)?,
                None | Some(TreeEntryKind::File | TreeEntryKind::ExecutableFile)
            )
        {
            return Ok(None);
        }
        let (Some(a), Some(b)) = (git_tree_entry_typed(self, ours, path)?, git_tree_entry_typed(self, theirs, path)?) else {
            return Ok(None);
        };
        let mut ids = vec![a, b];
        ids.extend(git_tree_entry_typed(self, base, path)?);
        let bytes = git_object_bytes(self, &ids)?;
        if bytes.len() != ids.len() {
            return Ok(None);
        }
        let mut bytes = bytes.into_iter();
        let (Some(a), Some(b)) = (bytes.next(), bytes.next()) else { return Ok(None) };
        Ok(Some([bytes.next().unwrap_or_default(), a, b]))
    }
}
