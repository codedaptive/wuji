use crate::merge_store::MergeStore;
use crate::Git;
use std::path::Path;
use wuji_types::{GitError, Oid, TreeEntryKind};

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
