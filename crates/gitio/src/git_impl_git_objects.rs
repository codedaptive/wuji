use crate::git_commit_info::git_commit_info;
use crate::git_commit_tree::git_commit_tree;
use crate::git_object_bytes::git_object_bytes;
use crate::git_trailers::git_trailers;
use crate::git_tree_entry::git_tree_entry;
use crate::git_tree_entry_kind::git_tree_entry_kind;
use crate::git_tree_entry_typed::git_tree_entry_typed;
use crate::git_tree_of::git_tree_of;
use crate::git_tree_of_files::git_tree_of_files;
use crate::git_tree_with_blobs::git_tree_with_blobs;
use crate::git_tree_with_paths_answered::git_tree_with_paths_answered;
use crate::git_with_trailers::git_with_trailers;
use crate::git_write_blob::git_write_blob;
use crate::git_error_from_vcs_error::git_error_from_vcs_error;
use crate::Git;
use ccvcslib::{GitVcs, Vcs};
use wuji_api::GitObjects;
use std::path::{Path, PathBuf};
use wuji_types::{CommitInfo, GitError, Oid, Person, TreeEntryError, TreeEntryKind, TreeWithPathsAnswerError};

impl GitObjects for Git {
    fn commit_info(&self, commit: &Oid) -> Result<CommitInfo, GitError> {
        git_commit_info(self, commit)
    }

    fn object_bytes(&self, ids: &[Oid]) -> Result<Vec<Vec<u8>>, GitError> {
        git_object_bytes(self, ids)
    }

    fn trailers(&self, message: &str) -> Result<Vec<(String, String)>, GitError> {
        git_trailers(self, message)
    }

    fn with_trailers(&self, message: &str, trailers: &[(String, String)]) -> Result<String, GitError> {
        git_with_trailers(self, message, trailers)
    }

    fn tree_of(&self, commit: &Oid) -> Result<Oid, GitError> {
        git_tree_of(self, commit)
    }

    fn tree_entry(&self, tree: &Oid, path: &Path) -> Result<Option<Oid>, GitError> {
        git_tree_entry(self, tree, path)
    }

    fn tree_entry_kind(&self, tree: &Oid, path: &Path) -> Result<Option<TreeEntryKind>, GitError> {
        git_tree_entry_kind(self, tree, path)
    }

    fn tree_entry_typed(&self, tree: &Oid, path: &Path) -> Result<Option<Oid>, TreeEntryError> {
        git_tree_entry_typed(self, tree, path)
    }

    fn write_blob(&self, bytes: &[u8]) -> Result<Oid, GitError> {
        git_write_blob(self, bytes)
    }

    fn tree_of_files(&self, files: &[(String, Oid)]) -> Result<Oid, GitError> {
        git_tree_of_files(self, files)
    }

    fn tree_with_blobs(&self, base: &Oid, blobs: &[(String, Oid)]) -> Result<Oid, GitError> {
        git_tree_with_blobs(self, base, blobs)
    }

    fn tree_with_paths_answered(
        &self, base: &Oid, from: &Oid, paths: &[PathBuf],
    ) -> Result<Oid, TreeWithPathsAnswerError> {
        git_tree_with_paths_answered(self, base, from, paths)
    }

    fn commit_tree(
        &self, tree: &Oid, parents: &[Oid], message: &str, author: Option<&Person>, committer: Option<&Person>,
    ) -> Result<Oid, GitError> {
        git_commit_tree(self, tree, parents, message, author, committer)
    }

    fn disk_usage_only(&self, refs: &[String]) -> Result<u64, GitError> {
        GitVcs::default().bytes_only_reached_by(&self.repo, refs).map_err(git_error_from_vcs_error)
    }
}
