use git_memory::GitMemory;
use land::LandRefs;
use wuji_api::{GitObjects, GitRefs, GitRemote};
use wuji_types::{Oid, PushLease, PushOutcome, PushRef, RefUpdate, UpdateRefsOutcome};

pub const CANDIDATE: &str = "refs/heads/candidate";
pub const ACTOR: &str = "zit@host";

pub fn refs() -> LandRefs {
    LandRefs { origin_branch: "main".into(), integration_branch: "integration".into(), remote: "origin".into() }
}

pub fn protected() -> Vec<String> {
    vec!["candidate".into()]
}

pub struct Fixture {
    pub git: GitMemory,
    pub remote: GitMemory,
    pub base: Oid,
    pub c1: Oid,
    pub c2: Oid,
    pub side: Oid,
}

impl Fixture {
    pub fn new() -> Self {
        let git = GitMemory::new("/repo");
        let remote = GitMemory::new("/remote");
        git.add_remote("origin", &remote);
        let tree = git.tree_of_files(&[]).unwrap();
        let base = git.commit_tree(&tree, &[], "base", None, None).unwrap();
        let c1 = git.commit_tree(&tree, &[base.clone()], "one", None, None).unwrap();
        let c2 = git.commit_tree(&tree, &[c1.clone()], "two", None, None).unwrap();
        let side = git.commit_tree(&tree, &[base.clone()], "side", None, None).unwrap();
        let push = PushRef { refname: "refs/heads/fixture-side".into(), new: Some(side.clone()), lease: PushLease::Absent };
        assert_eq!(git.push_labelled("origin", &[push], None, false).unwrap(), vec![PushOutcome::Pushed]);
        Self { git, remote, base, c1, c2, side }
    }

    pub fn local(&self) -> Option<Oid> {
        self.git.read_ref(CANDIDATE).unwrap()
    }

    pub fn remote_tip(&self) -> Option<Oid> {
        self.remote.read_ref(CANDIDATE).unwrap()
    }

    pub fn set_remote(&self, oid: &Oid) {
        let update = RefUpdate { refname: CANDIDATE.into(), old: self.remote_tip(), new: oid.clone() };
        assert_eq!(self.remote.update_refs(&[update]).unwrap(), UpdateRefsOutcome::Updated);
    }
}
