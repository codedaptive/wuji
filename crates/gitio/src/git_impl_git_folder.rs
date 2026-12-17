use crate::Git;
use wuji_api::GitFolder;
use std::path::{Path, PathBuf};
use wuji_types::{Exclude, FolderMoveOutcome, GitError, HookedCommitOutcome, IndexTreeError, NestedPin, Oid, OperationLabel, PathKind, Person, StatusPaths, Worktree};

impl GitFolder for Git {
    fn head(&self, folder: &Path) -> Result<(Option<String>, Option<Oid>), GitError> {
        Git::head(self, folder)
    }

    fn put_on_branch(&self, folder: &Path, full_ref: &str, label: Option<&OperationLabel>) -> Result<(), GitError> {
        Git::put_on_branch(self, folder, full_ref, label)
    }

    fn status_paths(&self, folder: &Path) -> Result<StatusPaths, GitError> {
        Git::status_paths(self, folder)
    }

    fn path_kind(&self, tree: &Oid, path: &Path) -> Result<Option<PathKind>, GitError> {
        Git::path_kind(self, tree, path)
    }

    fn index_tree(&self, folder: &Path) -> Result<Oid, IndexTreeError> {
        Git::index_tree(self, folder)
    }

    fn set_index(&self, folder: &Path, tree: &Oid) -> Result<(), GitError> {
        Git::set_index(self, folder, tree)
    }

    fn folder_move_with_receipts(
        &self, folder: &Path, old: &Oid, new: &Oid, receipts: &dyn Fn(&Path) -> bool,
    ) -> Result<FolderMoveOutcome, GitError> {
        Git::folder_move_with_receipts(self, folder, old, new, receipts)
    }

    fn write_blob_paths(&self, folder: &Path, tree: &Oid, paths: &[PathBuf]) -> Result<(), GitError> {
        Git::write_blob_paths(self, folder, tree, paths)
    }

    fn snapshot_tree_excluding(&self, base: &Oid, excludes: &[Exclude]) -> Result<Oid, GitError> {
        Git::snapshot_tree_excluding(self, base, excludes)
    }

    fn commit_with_hooks(
        &self, tree: &Oid, parents: &[Oid], message: &str, author: Option<&Person>, committer: Option<&Person>,
    ) -> Result<HookedCommitOutcome, GitError> {
        Git::commit_with_hooks(self, tree, parents, message, author, committer)
    }

    fn is_sparse(&self, folder: &Path) -> Result<bool, GitError> {
        Git::is_sparse(self, folder)
    }

    fn sparse_add(&self, folder: &Path, paths: &[String]) -> Result<(), GitError> {
        Git::sparse_add(self, folder, paths)
    }

    fn sparse_list(&self, folder: &Path) -> Result<Vec<PathBuf>, GitError> {
        Git::sparse_list(self, folder)
    }

    fn sparse_off(&self, folder: &Path) -> Result<(), GitError> {
        Git::sparse_off(self, folder)
    }

    fn sparse_set(&self, folder: &Path, paths: &[String]) -> Result<(), GitError> {
        Git::sparse_set(self, folder, paths)
    }

    fn nested_pins(&self, folder: &Path) -> Result<Vec<NestedPin>, GitError> {
        Git::nested_pins(self, folder)
    }

    fn worktree_add(&self, path: &Path, commit: &Oid, branch: Option<&str>) -> Result<(), GitError> {
        Git::worktree_add(self, path, commit, branch)
    }

    fn worktree_list(&self) -> Result<Vec<Worktree>, GitError> {
        Git::worktree_list(self)
    }

    fn worktree_remove(&self, path: &Path, force: bool) -> Result<(), GitError> {
        Git::worktree_remove(self, path, force)
    }

    fn worktree_fill(&self, folder: &Path) -> Result<(), GitError> {
        Git::worktree_fill(self, folder)
    }

    fn maintenance(&self) -> Result<(), GitError> {
        Git::maintenance(self)
    }
}
