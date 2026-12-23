use std::path::{Path, PathBuf};
use wuji_types::{CommitInfo, GitError, Oid, Person, TreeEntryError, TreeEntryKind, TreeWithPathsAnswerError};

pub trait GitObjects {
    fn commit_info(&self, commit: &Oid) -> Result<CommitInfo, GitError>;
    fn object_bytes(&self, ids: &[Oid]) -> Result<Vec<Vec<u8>>, GitError>;
    fn trailers(&self, message: &str) -> Result<Vec<(String, String)>, GitError>;
    fn with_trailers(&self, message: &str, trailers: &[(String, String)]) -> Result<String, GitError>;
    fn tree_of(&self, commit: &Oid) -> Result<Oid, GitError>;
    fn tree_entry(&self, tree: &Oid, path: &Path) -> Result<Option<Oid>, GitError>;
    fn tree_entry_kind(&self, tree: &Oid, path: &Path) -> Result<Option<TreeEntryKind>, GitError>;
    fn tree_entry_typed(&self, tree: &Oid, path: &Path) -> Result<Option<Oid>, TreeEntryError>;
    fn write_blob(&self, bytes: &[u8]) -> Result<Oid, GitError>;
    fn tree_of_files(&self, files: &[(String, Oid)]) -> Result<Oid, GitError>;
    fn tree_with_blobs(&self, base: &Oid, blobs: &[(String, Oid)]) -> Result<Oid, GitError>;
    fn tree_with_paths_answered(
        &self, base: &Oid, from: &Oid, paths: &[PathBuf],
    ) -> Result<Oid, TreeWithPathsAnswerError>;
    fn commit_tree(
        &self, tree: &Oid, parents: &[Oid], message: &str, author: Option<&Person>, committer: Option<&Person>,
    ) -> Result<Oid, GitError>;
    fn disk_usage_only(&self, refs: &[String]) -> Result<u64, GitError>;
}
