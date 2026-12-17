use std::path::{Path, PathBuf};
use wuji_types::{Exclude, FolderMoveOutcome, GitError, HookedCommitOutcome, IndexTreeError, NestedPin, Oid, OperationLabel, PathKind, Person, StatusPaths, Worktree};

pub trait GitFolder {
    fn head(&self, folder: &Path) -> Result<(Option<String>, Option<Oid>), GitError>;
    fn put_on_branch(&self, folder: &Path, full_ref: &str, label: Option<&OperationLabel>) -> Result<(), GitError>;
    fn status_paths(&self, folder: &Path) -> Result<StatusPaths, GitError>;
    fn path_kind(&self, tree: &Oid, path: &Path) -> Result<Option<PathKind>, GitError>;
    fn index_tree(&self, folder: &Path) -> Result<Oid, IndexTreeError>;
    fn set_index(&self, folder: &Path, tree: &Oid) -> Result<(), GitError>;
    fn folder_move_with_receipts(
        &self, folder: &Path, old: &Oid, new: &Oid, receipts: &dyn Fn(&Path) -> bool,
    ) -> Result<FolderMoveOutcome, GitError>;
    fn write_blob_paths(&self, folder: &Path, tree: &Oid, paths: &[PathBuf]) -> Result<(), GitError>;
    fn snapshot_tree_excluding(&self, base: &Oid, excludes: &[Exclude]) -> Result<Oid, GitError>;
    fn commit_with_hooks(
        &self, tree: &Oid, parents: &[Oid], message: &str, author: Option<&Person>, committer: Option<&Person>,
    ) -> Result<HookedCommitOutcome, GitError>;
    fn is_sparse(&self, folder: &Path) -> Result<bool, GitError>;
    fn sparse_add(&self, folder: &Path, paths: &[String]) -> Result<(), GitError>;
    fn sparse_list(&self, folder: &Path) -> Result<Vec<PathBuf>, GitError>;
    fn sparse_off(&self, folder: &Path) -> Result<(), GitError>;
    fn sparse_set(&self, folder: &Path, paths: &[String]) -> Result<(), GitError>;
    fn nested_pins(&self, folder: &Path) -> Result<Vec<NestedPin>, GitError>;
    fn worktree_add(&self, path: &Path, commit: &Oid, branch: Option<&str>) -> Result<(), GitError>;
    fn worktree_list(&self) -> Result<Vec<Worktree>, GitError>;
    fn worktree_remove(&self, path: &Path, force: bool) -> Result<(), GitError>;
    fn worktree_fill(&self, folder: &Path) -> Result<(), GitError>;
    fn maintenance(&self) -> Result<(), GitError>;
}
