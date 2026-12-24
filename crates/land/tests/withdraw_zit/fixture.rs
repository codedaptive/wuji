// codechi:test zit
use git_memory::GitMemory;
use land::LandRefs;
use wuji_api::{GitObjects, GitRefs};
use wuji_types::{ChangeId, Oid, RefUpdate, UpdateRefsOutcome};

pub const ZONE: &str = "land";
pub const ACTOR: &str = "zit@host";
pub const SQUASH_REF: &str = "refs/wuji/squash/land";
pub const REQUEST_REF: &str = "refs/wuji/request-squash/land/r1";
pub const CHANGE: &str = "klmnopqrstuvwxyzklmnopqrstuvwxyz";

pub fn refs() -> LandRefs {
    LandRefs { origin_branch: "main".into(), integration_branch: "integration".into(), remote: "origin".into() }
}

pub struct Fixture {
    pub git: GitMemory,
    pub base: Oid,
    pub squash: Oid,
    pub change: ChangeId,
}

impl Fixture {
    pub fn new(refname: &str) -> Self {
        let git = GitMemory::new("/repo");
        let blob = git.write_blob(b"base\n").unwrap();
        let tree = git.tree_of_files(&[("base".into(), blob)]).unwrap();
        let base = git.commit_tree(&tree, &[], "base\n", None, None).unwrap();
        let squash = git.commit_tree(&tree, &[base.clone()], &format!("squash\n\nWuji-Change-Id: {CHANGE}\n"), None, None).unwrap();
        let fx = Self { git, base, squash, change: ChangeId::parse(CHANGE).unwrap() };
        fx.set_ref("refs/heads/main", &fx.base);
        fx.set_ref("refs/heads/integration", &fx.base);
        fx.set_ref("refs/heads/request/r1", &fx.base);
        fx.set_ref("refs/heads/zone/land", &fx.base);
        fx.set_ref(refname, &fx.squash);
        fx
    }

    pub fn set_ref(&self, refname: &str, commit: &Oid) {
        let old = self.git.read_ref(refname).unwrap();
        let update = RefUpdate { refname: refname.into(), new: commit.clone(), old };
        assert_eq!(self.git.update_refs(&[update]).unwrap(), UpdateRefsOutcome::Updated);
    }

    pub fn child(&self, parent: &Oid, message: &str) -> Oid {
        let tree = self.git.tree_of(parent).unwrap();
        self.git.commit_tree(&tree, &[parent.clone()], message, None, None).unwrap()
    }
}
