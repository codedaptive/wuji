// codechi:test zit
use crate::tree_with_files::tree_with_files;
use git_memory::GitMemory;
use land::{squash_part_with_commit_hooks_settling, squash_with_commit_hooks_settling};
use std::path::Path;
use system_memory::Memory;
use wuji_api::{GitObjects, GitRefs, JoinOps, LogOps};
use wuji_types::{LandRefs, Oid, Receipts, RefUpdate, Squash, SquashAnswer, SquashPart, SquashPartAnswer, UpdateRefsOutcome};

pub const ZONE: &str = "land";
pub const ZONE_REF: &str = "refs/heads/zone/land";
pub const SQUASH_REF: &str = "refs/wuji/squash/land";
pub const ACTOR: &str = "zit@host";

pub fn refs() -> LandRefs {
    LandRefs { origin_branch: "main".into(), integration_branch: "integration".into(), remote: "origin".into() }
}
pub fn without(names: &[&str]) -> SquashPart { SquashPart::Without { requests: names.iter().map(|s| (*s).into()).collect() } }
pub fn fix(name: &str) -> SquashPart { SquashPart::Fix { request: name.into() } }
pub fn made(answer: SquashPartAnswer) -> Squash {
    match answer { SquashPartAnswer::Squashed(SquashAnswer::Made(s)) => s, other => panic!("expected Made: {other:?}") }
}

pub struct Fixture { pub git: GitMemory, pub base: Oid, pub fs: Memory }
impl Fixture {
    pub fn new() -> Self {
        let git = GitMemory::new("/repo");
        let blob = git.write_blob(b"base\n").unwrap();
        let tree = git.tree_of_files(&[("base".into(), blob)]).unwrap();
        let base = git.commit_tree(&tree, &[], "base\n", None, None).unwrap();
        let fx = Self { git, base, fs: Memory::new() };
        for name in ["refs/heads/main", "refs/heads/integration", ZONE_REF] { fx.set_ref(name, &fx.base); }
        fx
    }
    pub fn set_ref(&self, name: &str, value: &Oid) {
        let old = self.git.read_ref(name).unwrap();
        assert_eq!(self.git.update_refs(&[RefUpdate { refname: name.into(), new: value.clone(), old }]).unwrap(), UpdateRefsOutcome::Updated);
    }
    pub fn commit(&self, parent: &Oid, file: &str, content: &str, request: &str) -> Oid {
        let tree = self.git.tree_of(parent).unwrap();
        let blob = self.git.write_blob(content.as_bytes()).unwrap();
        let tree = tree_with_files(&self.git, &tree, &[(file.into(), blob)]);
        self.git.commit_tree(&tree, &[parent.clone()], &format!("{request}\n\nWuji-Request: {request}\n"), None, None).unwrap()
    }
    pub fn part<L: ?Sized + LogOps, J: ?Sized + JoinOps>(&self, log: &L, join: &J, part: &SquashPart) -> SquashPartAnswer {
        squash_part_with_commit_hooks_settling(&self.git, log, join, &self.fs, &refs(), ZONE, part, ACTOR, None, &Receipts(&|_: &Path| false)).unwrap().answer
    }
    pub fn squash<L: ?Sized + LogOps, J: ?Sized + JoinOps>(&self, log: &L, join: &J) -> Squash {
        match squash_with_commit_hooks_settling(&self.git, log, join, &refs(), ZONE, ACTOR, None, &Receipts(&|_: &Path| false)).unwrap().answer {
            SquashAnswer::Made(s) => s,
            other => panic!("expected Made: {other:?}"),
        }
    }
}
