use git_memory::GitMemory;
use land::LandRefs;
use std::path::Path;
use system_memory::Memory;
use wuji_api::{FileSystem, GitFolder, GitObjects, GitRefs};
use wuji_types::{Oid, RefUpdate, UpdateRefsOutcome};

pub const ID: &str = "klmnopqrstuvwxyzklmnopqrstuvwxyz";
pub const ACTOR: &str = "zit@host";
pub const RECEIPT: &str = "validation/r.txt";
pub const STATE: &str = "/repo/.git/wuji/landing.json";

pub fn refs() -> LandRefs {
    LandRefs { origin_branch: "main".into(), integration_branch: "integration".into(), remote: "origin".into() }
}

pub struct Fixture {
    pub git: GitMemory,
    pub fs: Memory,
    pub tree: Oid,
    pub base: Oid,
    pub squash: Oid,
}

impl Fixture {
    pub fn new() -> Self {
        let git = GitMemory::new("/repo");
        let fs = Memory::new();
        let tree = git.tree_of_files(&[]).unwrap();
        let base = git.commit_tree(&tree, &[], "base\n", None, None).unwrap();
        let squash = git.commit_tree(&tree, std::slice::from_ref(&base), "squash\n", None, None).unwrap();
        for (name, commit) in [("main", &base), ("integration", &squash)] {
            let update = RefUpdate { refname: format!("refs/heads/{name}"), old: None, new: commit.clone() };
            assert_eq!(git.update_refs(&[update]).unwrap(), UpdateRefsOutcome::Updated);
        }
        git.put_on_branch(Path::new("/repo"), "refs/heads/integration", None).unwrap();
        Self { git, fs, tree, base, squash }
    }

    pub fn landed(&self) {
        self.fs.write_whole(Path::new(STATE), self.state_text(&self.squash).as_bytes()).unwrap();
    }

    pub fn state_text(&self, integration: &Oid) -> String {
        format!("{{\"change_id\":\"{ID}\",\"zone\":\"land\",\"squash\":\"{}\",\"origin_at_start\":\"{}\",\"integration\":\"{integration}\"}}\n", self.squash, self.base)
    }

    pub fn state(&self) -> Option<String> {
        self.fs.read(Path::new(STATE)).unwrap().map(|bytes| String::from_utf8(bytes).unwrap())
    }

    pub fn branch(&self, name: &str) -> Oid {
        self.git.read_ref(&format!("refs/heads/{name}")).unwrap().unwrap()
    }
}
