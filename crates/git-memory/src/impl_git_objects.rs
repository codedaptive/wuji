use crate::{object::Object, trailers::trailers, with_trailers::with_trailers, GitMemory};
use std::path::{Path, PathBuf};
use wuji_api::GitObjects;
use wuji_types::{CommitInfo, GitError, Oid, Person, TreeEntryError, TreeEntryKind, TreeWithPathsAnswerError};

impl GitObjects for GitMemory {
    fn commit_info(&self, commit: &Oid) -> Result<CommitInfo, GitError> {
        self.begin("commit_info")?.commit_info(commit).cloned()
    }

    fn object_bytes(&self, ids: &[Oid]) -> Result<Vec<Vec<u8>>, GitError> {
        let store = self.begin("object_bytes")?;
        ids.iter().map(|id| store.object(id).map(Object::bytes)).collect()
    }

    fn disk_usage_only(&self, refs: &[String]) -> Result<u64, GitError> {
        self.begin("disk_usage_only")?.disk_usage_only(refs)
    }

    fn trailers(&self, message: &str) -> Result<Vec<(String, String)>, GitError> {
        drop(self.begin("trailers")?);
        Ok(trailers(message))
    }

    fn with_trailers(&self, message: &str, additions: &[(String, String)]) -> Result<String, GitError> {
        drop(self.begin("with_trailers")?);
        Ok(with_trailers(message, additions))
    }

    fn tree_of(&self, commit: &Oid) -> Result<Oid, GitError> {
        self.begin("tree_of")?.tree_of(commit)
    }

    fn tree_entry(&self, tree: &Oid, path: &Path) -> Result<Option<Oid>, GitError> {
        self.begin("tree_entry")?.blob_at(tree, path).map_err(GitError::from)
    }

    fn tree_entry_kind(&self, tree: &Oid, path: &Path) -> Result<Option<TreeEntryKind>, GitError> {
        Ok(self.begin("tree_entry_kind")?.entry(tree, path)?.map(|(kind, _)| kind))
    }

    fn tree_entry_typed(&self, tree: &Oid, path: &Path) -> Result<Option<Oid>, TreeEntryError> {
        self.begin("tree_entry_typed").map_err(TreeEntryError::Git)?.blob_at(tree, path)
    }

    fn write_blob(&self, bytes: &[u8]) -> Result<Oid, GitError> {
        self.begin("write_blob")?.insert(Object::Blob(bytes.to_vec()))
    }

    fn tree_of_files(&self, files: &[(String, Oid)]) -> Result<Oid, GitError> {
        self.begin("tree_of_files")?.tree_of_files(files)
    }

    fn tree_with_blobs(&self, base: &Oid, blobs: &[(String, Oid)]) -> Result<Oid, GitError> {
        self.begin("tree_with_blobs")?.tree_with_blobs(base, blobs)
    }

    fn tree_with_paths_answered(
        &self, base: &Oid, from: &Oid, paths: &[PathBuf],
    ) -> Result<Oid, TreeWithPathsAnswerError> {
        let mut store = self.begin("tree_with_paths_answered").map_err(TreeWithPathsAnswerError::Git)?;
        if let Some(message) = store.unreadable_answer.take() {
            return Err(TreeWithPathsAnswerError::Unreadable { message });
        }
        store.tree_with_paths_answered(base, from, paths)
    }

    fn commit_tree(
        &self, tree: &Oid, parents: &[Oid], message: &str, author: Option<&Person>, committer: Option<&Person>,
    ) -> Result<Oid, GitError> {
        self.begin("commit_tree")?.commit_tree(tree, parents, message, author, committer)
    }
}
