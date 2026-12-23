use super::{set_ref, Fixture};
use git_memory::GitMemory;
use oplog_memory::LogMemory;
use std::{path::PathBuf, sync::Arc};
use system_memory::Memory;
use wuji_api::{FileSystem, GitFolder, GitObjects, GitRepo, LogOps};

impl Fixture {
    pub fn new() -> Self {
        let top = PathBuf::from("/wuji-fixture/repo");
        let files = Arc::new(Memory::new());
        let git: &'static GitMemory = Box::leak(Box::new(GitMemory::new(&top).with_files(files.clone())));
        let mut blobs = Vec::new();
        for (path, content) in [
            ("Cargo.toml", "# root build file\n"), ("README", "root file\n"),
            ("kit/zone/file", "zone\n"), ("kit/zone/conflict", "base\n"),
            ("kit/dependency/file", "dependency\n"), ("needed/file", "needed\n"), ("other/file", "other\n"),
        ] {
            files.write_whole(&top.join(path), content.as_bytes()).unwrap();
            blobs.push((path.into(), git.write_blob(content.as_bytes()).unwrap()));
        }
        let tree = git.tree_of_files(&blobs).unwrap();
        let head = git.commit_tree(&tree, &[], "folder fixture", None, None).unwrap();
        set_ref(git, "refs/heads/main", None, &head);
        git.worktree_fill(&top).unwrap();
        let common = git.common_dir().unwrap();
        let log = LogMemory::new(git);
        assert!(log.recover().unwrap().is_empty());
        Self { top, git, log, files, head, common }
    }
}
