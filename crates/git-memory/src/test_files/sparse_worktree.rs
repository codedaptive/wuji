use super::TestFiles;
use crate::GitMemory;
use std::path::PathBuf;
use std::sync::Arc;

impl TestFiles {
    pub(crate) fn sparse_worktree() -> (GitMemory, Arc<Self>, PathBuf, wuji_types::Oid) {
        use wuji_api::{GitFolder, GitObjects, GitRepo};
        let (git, files) = Self::repo();
        let entries = [
            ("top", "top\n"), ("src/a", "a\n"), ("src/deep/c", "c\n"), ("src2/b", "b\n"), ("other/d", "d\n"),
        ].map(|(path, text)| (path.into(), git.write_blob(text.as_bytes()).unwrap()));
        let tree = git.tree_of_files(&entries).unwrap();
        let id = git.commit_tree(&tree, &[], "base\n", None, None).unwrap();
        let path = git.repo().join("linked");
        git.worktree_add(&path, &id, Some("topic")).unwrap();
        (git, files, path, tree)
    }
}
