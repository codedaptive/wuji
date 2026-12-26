use git_memory::GitMemory;
use wuji_types::{AbsorbAnswer, JoinRunError, Oid, Person, RefUpdate, UpdateRefsOutcome};
use oplog_memory::LogMemory;
use wuji_api::{GitObjects, GitRefs};

pub const ZONE: &str = "zit-zone";
pub const ZONE_REF: &str = "refs/heads/zone/zit-zone";
pub const REQUEST_REF: &str = "refs/heads/request/zit";
pub const PARENT_REF: &str = "refs/heads/topic";
pub const BRANCH_REF: &str = "refs/heads/topic-fix";
pub const ACTOR: &str = "absorb-caller";
pub const PATH: &str = "story";

pub struct Fixture {
    pub git: GitMemory,
}

impl Fixture {
    pub fn new() -> Self {
        Self { git: GitMemory::new(if cfg!(windows) { r"C:\repo" } else { "/repo" }) }
    }

    pub fn tree(&self, files: &[(&str, &[u8])]) -> Oid {
        let blobs: Vec<(String, Oid)> =
            files.iter().map(|(path, bytes)| (path.to_string(), self.git.write_blob(bytes).unwrap())).collect();
        self.git.tree_of_files(&blobs).unwrap()
    }

    pub fn commit(&self, files: &[(&str, &[u8])], parents: &[&Oid], message: &str) -> Oid {
        let parents: Vec<Oid> = parents.iter().map(|parent| (*parent).clone()).collect();
        let author = Person { name: "Fixture Author".into(), email: "author@example.invalid".into(), date: Some("1700000000 +0530".into()) };
        let committer = Person { name: "Fixture Committer".into(), email: "committer@example.invalid".into(), date: Some("1700000999 +0000".into()) };
        self.git.commit_tree(&self.tree(files), &parents, message, Some(&author), Some(&committer)).unwrap()
    }

    pub fn set_ref(&self, name: &str, id: &Oid) {
        let old = self.git.read_ref(name).unwrap();
        let update = RefUpdate { refname: name.into(), old, new: id.clone() };
        assert_eq!(self.git.update_refs(&[update]).unwrap(), UpdateRefsOutcome::Updated);
    }

    pub fn checkout(&self, zone: &Oid, request: &Oid) {
        self.set_ref(ZONE_REF, zone);
        self.set_ref(REQUEST_REF, request);
    }

    pub fn absorb(&self, log: &LogMemory<'_, GitMemory>, base: &Oid, tree: &Oid, paths: &[&str]) -> Result<AbsorbAnswer, JoinRunError> {
        let paths: Vec<String> = paths.iter().map(|path| path.to_string()).collect();
        join::absorb(&self.git, log, ZONE, REQUEST_REF, base, tree, &paths, ACTOR)
    }

    pub fn absorb_checkout(&self, log: &LogMemory<'_, GitMemory>, base: &Oid, tree: &Oid, paths: &[&str]) -> Result<AbsorbAnswer, JoinRunError> {
        let paths: Vec<String> = paths.iter().map(|path| path.to_string()).collect();
        join::absorb_checkout(&self.git, log, PARENT_REF, BRANCH_REF, base, tree, &paths, ACTOR)
    }
}
