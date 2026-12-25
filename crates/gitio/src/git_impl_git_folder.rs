use crate::git_commit_with_hooks::git_commit_with_hooks;
use crate::git_folder_move_with_receipts::git_folder_move_with_receipts;
use crate::git_head::git_head;
use crate::git_index_tree::git_index_tree;
use crate::git_is_sparse::git_is_sparse;
use crate::git_maintenance::git_maintenance;
use crate::git_nested_pins::git_nested_pins;
use crate::git_path_kind::git_path_kind;
use crate::git_put_on_branch::git_put_on_branch;
use crate::git_set_index::git_set_index;
use crate::git_snapshot_tree_excluding::git_snapshot_tree_excluding;
use crate::git_sparse_add::git_sparse_add;
use crate::git_sparse_list::git_sparse_list;
use crate::git_sparse_off::git_sparse_off;
use crate::git_sparse_set::git_sparse_set;
use crate::git_status_paths::git_status_paths;
use crate::git_worktree_add::git_worktree_add;
use crate::git_worktree_fill::git_worktree_fill;
use crate::git_worktree_list::git_worktree_list;
use crate::git_worktree_remove::git_worktree_remove;
use crate::git_write_blob_paths::git_write_blob_paths;
use crate::Git;
use wuji_api::GitFolder;
use std::path::{Path, PathBuf};
use wuji_types::{Exclude, FolderMoveOutcome, GitError, HookedCommitOutcome, IndexTreeError, NestedPin, Oid, OperationLabel, PathKind, Person, StatusPaths, Worktree};

impl GitFolder for Git {
    fn head(&self, folder: &Path) -> Result<(Option<String>, Option<Oid>), GitError> {
        git_head(self, folder)
    }

    fn put_on_branch(&self, folder: &Path, full_ref: &str, label: Option<&OperationLabel>) -> Result<(), GitError> {
        git_put_on_branch(self, folder, full_ref, label)
    }

    fn status_paths(&self, folder: &Path) -> Result<StatusPaths, GitError> {
        git_status_paths(self, folder)
    }

    fn path_kind(&self, tree: &Oid, path: &Path) -> Result<Option<PathKind>, GitError> {
        git_path_kind(self, tree, path)
    }

    fn index_tree(&self, folder: &Path) -> Result<Oid, IndexTreeError> {
        git_index_tree(self, folder)
    }

    fn set_index(&self, folder: &Path, tree: &Oid) -> Result<(), GitError> {
        git_set_index(self, folder, tree)
    }

    fn folder_move_with_receipts(
        &self, folder: &Path, old: &Oid, new: &Oid, receipts: &dyn Fn(&Path) -> bool,
    ) -> Result<FolderMoveOutcome, GitError> {
        git_folder_move_with_receipts(self, folder, old, new, receipts)
    }

    fn write_blob_paths(&self, folder: &Path, tree: &Oid, paths: &[PathBuf]) -> Result<(), GitError> {
        git_write_blob_paths(self, folder, tree, paths)
    }

    fn snapshot_tree_excluding(&self, base: &Oid, excludes: &[Exclude]) -> Result<Oid, GitError> {
        git_snapshot_tree_excluding(self, base, excludes)
    }

    fn commit_with_hooks(
        &self, tree: &Oid, parents: &[Oid], message: &str, author: Option<&Person>, committer: Option<&Person>,
    ) -> Result<HookedCommitOutcome, GitError> {
        git_commit_with_hooks(self, tree, parents, message, author, committer)
    }

    fn is_sparse(&self, folder: &Path) -> Result<bool, GitError> {
        git_is_sparse(self, folder)
    }

    fn sparse_add(&self, folder: &Path, paths: &[String]) -> Result<(), GitError> {
        git_sparse_add(self, folder, paths)
    }

    fn sparse_list(&self, folder: &Path) -> Result<Vec<PathBuf>, GitError> {
        git_sparse_list(self, folder)
    }

    fn sparse_off(&self, folder: &Path) -> Result<(), GitError> {
        git_sparse_off(self, folder)
    }

    fn sparse_set(&self, folder: &Path, paths: &[String]) -> Result<(), GitError> {
        git_sparse_set(self, folder, paths)
    }

    fn nested_pins(&self, folder: &Path) -> Result<Vec<NestedPin>, GitError> {
        git_nested_pins(self, folder)
    }

    fn worktree_add(&self, path: &Path, commit: &Oid, branch: Option<&str>) -> Result<(), GitError> {
        git_worktree_add(self, path, commit, branch)
    }

    fn worktree_list(&self) -> Result<Vec<Worktree>, GitError> {
        git_worktree_list(self)
    }

    fn worktree_remove(&self, path: &Path, force: bool) -> Result<(), GitError> {
        git_worktree_remove(self, path, force)
    }

    fn worktree_fill(&self, folder: &Path) -> Result<(), GitError> {
        git_worktree_fill(self, folder)
    }

    fn maintenance(&self) -> Result<(), GitError> {
        git_maintenance(self)
    }
}
