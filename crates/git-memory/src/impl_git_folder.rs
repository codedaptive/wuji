use crate::{check_paths::check_paths, GitMemory};
use std::path::{Path, PathBuf};
use wuji_api::{FileSystem, GitFolder};
use wuji_types::{path_text, Exclude, FolderMoveOutcome, GitError, HookedCommitOutcome, IndexTreeError, NestedPin,
    Oid, OperationLabel, PathKind, Person, StatusPaths, Worktree};

impl GitFolder for GitMemory {
    fn head(&self, folder: &Path) -> Result<(Option<String>, Option<Oid>), GitError> {
        let store = self.begin_at("head", folder)?;
        let key = self.folder_key(&store, folder);
        store.head(
            &key,
            &["-c", "diff.autoRefreshIndex=false", "status", "--porcelain=v2", "--branch", "-z",
                "--untracked-files=no", "--no-renames", "--ignore-submodules=all"],
            "fatal: bad object HEAD",
        )
    }

    fn put_on_branch(
        &self, folder: &Path, full_ref: &str, label: Option<&OperationLabel>,
    ) -> Result<(), GitError> {
        let mut store = self.begin_at("put_on_branch", folder)?;
        let key = self.folder_key(&store, folder);
        store.put_on_branch(&key, full_ref, label)
    }

    fn path_kind(&self, tree: &Oid, path: &Path) -> Result<Option<PathKind>, GitError> {
        self.begin_at("path_kind", path)?.path_kind(tree, path)
    }

    fn index_tree(&self, folder: &Path) -> Result<Oid, IndexTreeError> {
        let mut store = self.begin_at("index_tree", folder).map_err(IndexTreeError::Git)?;
        let key = self.folder_key(&store, folder);
        store.index_tree(&key)
    }

    fn set_index(&self, folder: &Path, tree: &Oid) -> Result<(), GitError> {
        let mut store = self.begin_at("set_index", folder)?;
        let key = self.folder_key(&store, folder);
        store.set_index(&key, tree)
    }

    fn commit_with_hooks(
        &self, tree: &Oid, parents: &[Oid], message: &str, author: Option<&Person>, committer: Option<&Person>,
    ) -> Result<HookedCommitOutcome, GitError> {
        self.begin("commit_with_hooks")?.commit_with_hooks(tree, parents, message, author, committer)
    }

    fn sparse_set(&self, folder: &Path, paths: &[String]) -> Result<(), GitError> {
        let mut store = self.begin_at("sparse_set", folder)?;
        let key = self.folder_key(&store, folder);
        check_paths(paths)?;
        let below = self.subfolder_paths(folder, &key, paths, &["sparse-checkout", "set", "--cone", "--"])?;
        store.sparse_set(self.files("sparse_set")?, &key, &below)
    }

    fn sparse_add(&self, folder: &Path, paths: &[String]) -> Result<(), GitError> {
        let mut store = self.begin_at("sparse_add", folder)?;
        let key = self.folder_key(&store, folder);
        check_paths(paths)?;
        let below = self.subfolder_paths(folder, &key, paths, &["sparse-checkout", "add", "--"])?;
        store.sparse_add(self.files("sparse_add")?, &key, &below)
    }

    fn sparse_list(&self, folder: &Path) -> Result<Vec<PathBuf>, GitError> {
        let store = self.begin_at("sparse_list", folder)?;
        let key = self.folder_key(&store, folder);
        store.sparse_list(&key)
    }

    fn sparse_off(&self, folder: &Path) -> Result<(), GitError> {
        let mut store = self.begin_at("sparse_off", folder)?;
        let key = self.folder_key(&store, folder);
        store.sparse_off(self.files("sparse_off")?, &key)
    }

    fn is_sparse(&self, folder: &Path) -> Result<bool, GitError> {
        let store = self.begin_at("is_sparse", folder)?;
        let key = self.folder_key(&store, folder);
        store.is_sparse(&key)
    }

    fn maintenance(&self) -> Result<(), GitError> {
        self.begin("maintenance")?.maintenance()
    }

    fn nested_pins(&self, folder: &Path) -> Result<Vec<NestedPin>, GitError> {
        let store = self.begin_at("nested_pins", folder)?;
        let key = self.folder_key(&store, folder);
        store.nested_pins(&key)
    }

    fn status_paths(&self, folder: &Path) -> Result<StatusPaths, GitError> {
        let store = self.begin_at("status_paths", folder)?;
        let key = self.folder_key(&store, folder);
        store.status_paths(self.files("status_paths")?, &key)
    }

    fn write_blob_paths(&self, folder: &Path, tree: &Oid, paths: &[PathBuf]) -> Result<(), GitError> {
        let mut store = self.begin_at("write_blob_paths", folder)?;
        let key = self.folder_key(&store, folder);
        let texts = paths.iter().map(|path| path_text(path)).collect::<Result<Vec<_>, _>>()?;
        let below = self.subfolder_paths(folder, &key, &texts, &["ls-tree", "-z", tree.as_str(), "--"])?
            .into_iter().map(PathBuf::from).collect::<Vec<_>>();
        store.write_blob_paths(self.files("write_blob_paths")?, &key, tree, &below)
    }

    fn snapshot_tree_excluding(&self, base: &Oid, excludes: &[Exclude]) -> Result<Oid, GitError> {
        self.begin("snapshot_tree_excluding")?.snapshot_tree_excluding(
            self.files("snapshot_tree_excluding")?, &self.folder, base, excludes,
        )
    }

    fn folder_move_with_receipts(
        &self, folder: &Path, old: &Oid, new: &Oid, receipts: &dyn Fn(&Path) -> bool,
    ) -> Result<FolderMoveOutcome, GitError> {
        let mut store = self.begin_at("folder_move_with_receipts", folder)?;
        let key = self.folder_key(&store, folder);
        store.folder_move_with_receipts(self.files("folder_move_with_receipts")?, &key, old, new, receipts)
    }

    fn worktree_add(&self, path: &Path, commit: &Oid, branch: Option<&str>) -> Result<(), GitError> {
        let mut store = self.begin_at("worktree_add", path)?;
        let files = self.files("worktree_add")?;
        let key = files.realpath_forgiving(&self.folder.join(path));
        store.worktree_add(files, &key, commit, branch)
    }

    fn worktree_list(&self) -> Result<Vec<Worktree>, GitError> {
        let files = self.files.as_ref().map(|files| files.0.as_ref() as &dyn FileSystem);
        self.begin("worktree_list")?.worktree_list(files, &self.top)
    }

    fn worktree_remove(&self, path: &Path, force: bool) -> Result<(), GitError> {
        let mut store = self.begin_at("worktree_remove", path)?;
        let key = self.worktree_key(&store, &self.folder.join(path));
        store.worktree_remove(self.files("worktree_remove")?, &self.top, &key, force)
    }

    fn worktree_fill(&self, folder: &Path) -> Result<(), GitError> {
        let mut store = self.begin_at("worktree_fill", folder)?;
        let key = self.worktree_key(&store, folder);
        store.worktree_fill(self.files("worktree_fill")?, &key)
    }
}
