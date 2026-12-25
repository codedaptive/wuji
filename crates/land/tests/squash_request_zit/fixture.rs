use crate::tree_with_files::tree_with_files;
use git_memory::GitMemory;
use join_memory::{JoinMemory, JoinMemoryAnswer};
use land::squash_request_with_commit_hooks;
use oplog_memory::LogMemory;
use std::path::Path;
use system_memory::Memory;
use wuji_api::{GitFolder, GitObjects, GitRefs};
use wuji_types::{LandRefs, MappedReplay, Oid, Receipts, RefUpdate, ReplayResult, Settled, Squash, SquashAnswer, SquashRequestAnswer, UpdateRefsOutcome};

pub const ZONE: &str = "land";
pub const REQUEST: &str = "docs";
pub const ZONE_REF: &str = "refs/heads/zone/land";
pub const REQUEST_REF: &str = "refs/heads/request/docs";
pub const REQUEST_SQUASH_REF: &str = "refs/wuji/request-squash/land/docs";
pub const ACTOR: &str = "zit@host";

pub fn refs() -> LandRefs {
    LandRefs { origin_branch: "main".into(), integration_branch: "integration".into(), remote: "origin".into() }
}

pub struct Fixture {
    pub git: GitMemory,
    pub fs: Memory,
    pub base: Oid,
}

impl Fixture {
    pub fn new() -> Self {
        let git = GitMemory::new("/repo");
        let blob = git.write_blob(b"base\n").unwrap();
        let tree = git.tree_of_files(&[("base".into(), blob)]).unwrap();
        let base = git.commit_tree(&tree, &[], "base\n", None, None).unwrap();
        let fx = Self { git, fs: Memory::new(), base };
        for name in ["refs/heads/main", "refs/heads/integration", ZONE_REF, REQUEST_REF, "refs/heads/wuji-top"] {
            fx.set_ref(name, &fx.base);
        }
        fx.git.put_on_branch(Path::new("/repo"), "refs/heads/wuji-top", None).unwrap();
        fx
    }

    pub fn set_ref(&self, name: &str, oid: &Oid) {
        let old = self.git.read_ref(name).unwrap();
        let update = RefUpdate { refname: name.into(), old, new: oid.clone() };
        assert_eq!(self.git.update_refs(&[update]).unwrap(), UpdateRefsOutcome::Updated);
    }

    pub fn commit(&self, parent: &Oid, files: &[(&str, &str)], subject: &str, request: &str) -> Oid {
        let tree = self.git.tree_of(parent).unwrap();
        let entries = files.iter().map(|(path, value)| (path.to_string(), self.git.write_blob(value.as_bytes()).unwrap())).collect::<Vec<_>>();
        let tree = tree_with_files(&self.git, &tree, &entries);
        self.git.commit_tree(&tree, &[parent.clone()], &format!("{subject}\n\nWuji-Request: {request}\n"), None, None).unwrap()
    }

    pub fn squash(&self, log: &LogMemory<'_, GitMemory>, join: &JoinMemory<'_, GitMemory>, base: &Oid) -> SquashRequestAnswer {
        squash_request_with_commit_hooks(&self.git, log, join, &self.fs, &refs(), ZONE, REQUEST, REQUEST_REF,
            Some(base), ACTOR, None, &Receipts(&|_: &Path| false)).unwrap().answer
    }
}

pub fn answer_clean(join: &JoinMemory<'_, GitMemory>, commit: &Oid) {
    join.set_answer(JoinMemoryAnswer::ReplayMappedById(Ok(Settled {
        answer: MappedReplay { result: ReplayResult::Clean(commit.clone()), mapped: vec![] }, settled: vec![],
    })));
}

pub fn made(answer: SquashRequestAnswer) -> Squash {
    match answer {
        SquashRequestAnswer::Squashed(SquashAnswer::Made(squash)) => squash,
        other => panic!("expected Made: {other:?}"),
    }
}
