use std::path::Path;
use wuji_types::{GitError, Oid};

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
