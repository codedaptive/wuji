use crate::GitMemory;
use std::path::{Path, PathBuf};
use wuji_api::GitFolder;
use wuji_types::{Exclude, FolderMoveOutcome, GitError, HookedCommitOutcome, IndexTreeError, NestedPin,
    Oid, OperationLabel, PathKind, Person, StatusPaths, Worktree};

impl GitFolder for GitMemory {
    fn head(&self, folder: &Path) -> Result<(Option<String>, Option<Oid>), GitError> {
        self.begin_at("head", folder)?.head(
            folder,
            &["-c", "diff.autoRefreshIndex=false", "status", "--porcelain=v2", "--branch", "-z",
                "--untracked-files=no", "--no-renames", "--ignore-submodules=all"],
            "fatal: bad object HEAD",
        )
    }

    fn put_on_branch(
        &self, folder: &Path, full_ref: &str, label: Option<&OperationLabel>,
    ) -> Result<(), GitError> {
        self.begin_at("put_on_branch", folder)?.put_on_branch(folder, full_ref, label)
    }

    fn path_kind(&self, tree: &Oid, path: &Path) -> Result<Option<PathKind>, GitError> {
        self.begin_at("path_kind", path)?.path_kind(tree, path)
    }

    fn index_tree(&self, folder: &Path) -> Result<Oid, IndexTreeError> {
        self.begin_at("index_tree", folder).map_err(IndexTreeError::Git)?.index_tree(folder)
    }

    fn set_index(&self, folder: &Path, tree: &Oid) -> Result<(), GitError> {
        self.begin_at("set_index", folder)?.set_index(folder, tree)
    }

    fn commit_with_hooks(
        &self, tree: &Oid, parents: &[Oid], message: &str, author: Option<&Person>, committer: Option<&Person>,
    ) -> Result<HookedCommitOutcome, GitError> {
        self.begin("commit_with_hooks")?.commit_with_hooks(tree, parents, message, author, committer)
    }

    fn sparse_set(&self, folder: &Path, paths: &[String]) -> Result<(), GitError> {
        self.begin_at("sparse_set", folder)?.sparse_set(self.files("sparse_set")?, folder, paths)
    }

    fn sparse_add(&self, folder: &Path, paths: &[String]) -> Result<(), GitError> {
        self.begin_at("sparse_add", folder)?.sparse_add(self.files("sparse_add")?, folder, paths)
    }

    fn sparse_list(&self, folder: &Path) -> Result<Vec<PathBuf>, GitError> {
        self.begin_at("sparse_list", folder)?.sparse_list(folder)
    }

    fn sparse_off(&self, folder: &Path) -> Result<(), GitError> {
        self.begin_at("sparse_off", folder)?.sparse_off(self.files("sparse_off")?, folder)
    }

    fn is_sparse(&self, folder: &Path) -> Result<bool, GitError> {
        self.begin_at("is_sparse", folder)?.is_sparse(folder)
    }

    fn maintenance(&self) -> Result<(), GitError> {
        self.begin("maintenance")?.maintenance()
    }

    fn nested_pins(&self, folder: &Path) -> Result<Vec<NestedPin>, GitError> {
        self.begin_at("nested_pins", folder)?.nested_pins(folder)
    }

    fn status_paths(&self, folder: &Path) -> Result<StatusPaths, GitError> {
        self.begin_at("status_paths", folder)?.status_paths(self.files("status_paths")?, folder)
    }

    fn write_blob_paths(&self, folder: &Path, tree: &Oid, paths: &[PathBuf]) -> Result<(), GitError> {
        self.begin_at("write_blob_paths", folder)?.write_blob_paths(
            self.files("write_blob_paths")?, folder, tree, paths,
        )
    }

    fn snapshot_tree_excluding(&self, base: &Oid, excludes: &[Exclude]) -> Result<Oid, GitError> {
        self.begin("snapshot_tree_excluding")?.snapshot_tree_excluding(
            self.files("snapshot_tree_excluding")?, &self.folder, base, excludes,
        )
    }

    fn folder_move_with_receipts(
        &self, folder: &Path, old: &Oid, new: &Oid, receipts: &dyn Fn(&Path) -> bool,
    ) -> Result<FolderMoveOutcome, GitError> {
        self.begin_at("folder_move_with_receipts", folder)?.folder_move_with_receipts(
            self.files("folder_move_with_receipts")?, folder, old, new, receipts,
        )
    }

    fn worktree_add(&self, path: &Path, commit: &Oid, branch: Option<&str>) -> Result<(), GitError> {
        self.begin_at("worktree_add", path)?.worktree_add(
            self.files("worktree_add")?, &self.folder.join(path), commit, branch,
        )
    }

    fn worktree_list(&self) -> Result<Vec<Worktree>, GitError> {
        self.begin("worktree_list")?.worktree_list(&self.top)
    }

    fn worktree_remove(&self, path: &Path, force: bool) -> Result<(), GitError> {
        self.begin_at("worktree_remove", path)?.worktree_remove(
            self.files("worktree_remove")?, &self.top, &self.folder.join(path), force,
        )
    }

    fn worktree_fill(&self, folder: &Path) -> Result<(), GitError> {
        self.begin_at("worktree_fill", folder)?.worktree_fill(self.files("worktree_fill")?, folder)
    }
}
