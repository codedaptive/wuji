use super::{fixture_target, set_ref, Fixture};
use git_memory::GitMemory;
use oplog_memory::LogMemory;
use std::{path::PathBuf, sync::Arc};
use system_memory::Memory;
use wuji_api::{FileSystem, GitFolder, GitObjects};

impl Fixture {
    pub fn new(extra: &[(&str, &[u8])]) -> Self {
        let top = PathBuf::from("/wuji-fixture/snapshot-folder");
        let files = Arc::new(Memory::new());
        let git: &'static GitMemory = Box::leak(Box::new(GitMemory::new(&top).with_files(files.clone())));
        let mut blobs = Vec::new();
        for (path, bytes) in std::iter::once(("root.txt", b"base\n".as_slice())).chain(extra.iter().copied()) {
            files.write_whole(&top.join(path), bytes).unwrap();
            blobs.push((path.to_owned(), git.write_blob(bytes).unwrap()));
        }
        let tree = git.tree_of_files(&blobs).unwrap();
        let head = git.commit_tree(&tree, &[], "fixture", None, None).unwrap();
        set_ref(git, "refs/heads/main", None, &head);
        git.worktree_fill(&top).unwrap();
        let log = LogMemory::new(git);
        Self { top, files, git, log, head, target: fixture_target(), refname: "refs/wuji/snap/snapshot-zone/request-17".into() }
    }
}
