// codechi:test zut
use git_memory::GitMemory;
use oplog_memory::Memory;
use wuji_api::{GitObjects, GitRefs, GitRepo};
use wuji_types::{Oid, RefUpdate, UpdateRefsOutcome};

pub struct StandIns {
    pub git: GitMemory,
    pub memory: Memory,
}

impl StandIns {
    pub fn new() -> Self {
        let git = GitMemory::new(if cfg!(windows) { r"C:\repo" } else { "/repo" });
        let memory = Memory::new(&git.common_dir().unwrap());
        Self { git, memory }
    }

    pub fn commit(&self, parents: &[Oid], text: &str) -> Oid {
        let blob = self.git.write_blob(text.as_bytes()).unwrap();
        let tree = self.git.tree_of_files(&[("file".into(), blob)]).unwrap();
        self.git.commit_tree(&tree, parents, text, None, None).unwrap()
    }

    pub fn set_ref(&self, name: &str, new: &Oid) {
        let update = RefUpdate {
            refname: name.into(),
            old: self.git.read_ref(name).unwrap(),
            new: new.clone(),
        };
        assert_eq!(self.git.update_refs(&[update]).unwrap(), UpdateRefsOutcome::Updated);
    }
}
