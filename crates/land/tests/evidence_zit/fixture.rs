use git_memory::GitMemory;
use wuji_api::{GitObjects, GitRefs};
use wuji_types::{Oid, RefUpdate, UpdateRefsOutcome};

pub const ACTOR: &str = "zit@host";

pub struct Fixture {
    pub git: GitMemory,
    pub base: Oid,
    pub other: Oid,
}

impl Fixture {
    pub fn new() -> Self {
        let git = GitMemory::new("/repo");
        let base_blob = git.write_blob(b"base\n").unwrap();
        let base_tree = git.tree_of_files(&[("a.txt".into(), base_blob)]).unwrap();
        let base = git.commit_tree(&base_tree, &[], "base\n", None, None).unwrap();
        let other_blob = git.write_blob(b"other\n").unwrap();
        let other_tree = git.tree_of_files(&[("a.txt".into(), other_blob)]).unwrap();
        let other = git.commit_tree(&other_tree, std::slice::from_ref(&base), "other\n", None, None).unwrap();
        Self { git, base, other }
    }

    pub fn hand_record(&self, refname: &str, text: &str) {
        let blob = self.git.write_blob(text.as_bytes()).unwrap();
        let tree = self.git.tree_of_files(&[("evidence.json".into(), blob)]).unwrap();
        let commit = self.git.commit_tree(&tree, &[], "evidence by hand\n", None, None).unwrap();
        self.set_ref(refname, commit);
    }

    pub fn set_ref(&self, refname: &str, commit: Oid) {
        let update = RefUpdate { refname: refname.into(), new: commit, old: None };
        assert_eq!(self.git.update_refs(&[update]).unwrap(), UpdateRefsOutcome::Updated);
    }
}
