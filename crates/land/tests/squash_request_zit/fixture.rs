use crate::plain_git::{commit, plain, set_identity, tree};
use crate::require_evidence_done::require_evidence_done;
use crate::require_none::REQUIRE_NONE;
use crate::require_publish_done::require_publish_done;
use gitio::{Git, Oid};
use join::Receipts;
use land::{land_batch_checked_settling, publish_with_push_judged_recorded, squash_request_with_commit_hooks,
    squash_with_commit_hooks_settling, BatchLandAnswer, LandRefs, PublishAnswer, Squash, SquashAnswer, SquashRequestAnswer};
use std::path::Path;
use testkit::TestRepo;

pub const ZONE: &str = "land";
pub const REQUEST: &str = "docs";
pub const ZONE_REF: &str = "refs/heads/zone/land";
pub const REQUEST_REF: &str = "refs/heads/request/docs";
pub const SQUASH_REF: &str = "refs/wuji/squash/land";
pub const REQUEST_SQUASH_REF: &str = "refs/wuji/request-squash/land/docs";
pub const ACTOR: &str = "zit@host";

pub fn refs() -> LandRefs {
    LandRefs { origin_branch: "main".into(), integration_branch: "integration".into(), remote: "origin".into() }
}

pub struct Fixture {
    pub repo: TestRepo,
    pub git: Git,
    pub base: Oid,
    _remote: TestRepo,
}

impl Fixture {
    pub fn new() -> Self {
        let repo = TestRepo::new().unwrap();
        let git = Git::new(&repo.path);
        set_identity(&repo.path);
        let base = commit(&git, &tree(&git, &[("base", "base\n")]), &[], "base\n");
        let remote = TestRepo::new().unwrap();
        let bare = remote.path.join("remote.git");
        plain(&remote.path, &["init", "--bare", "--object-format=sha1", bare.to_str().unwrap()], &[]);
        let fx = Self { repo, git, base, _remote: remote };
        for name in ["refs/heads/main", "refs/heads/integration", ZONE_REF, REQUEST_REF] {
            fx.set_ref(name, &fx.base);
        }
        fx.run(&["remote", "add", "origin", bare.to_str().unwrap()]);
        fx.run(&["push", "origin", "refs/heads/main:refs/heads/main"]);
        fx
    }
    pub fn run(&self, args: &[&str]) -> String {
        String::from_utf8(plain(&self.repo.path, args, &[])).unwrap().trim().to_string()
    }
    pub fn set_ref(&self, name: &str, oid: &Oid) { self.run(&["update-ref", name, oid.as_str()]); }
    pub fn get(&self, name: &str) -> Option<Oid> { self.git.read_ref(name).unwrap() }
    pub fn commit(&self, parent: &Oid, files: &[(&str, &str)], subject: &str, request: &str) -> Oid {
        let message = format!("{subject}\n\nWuji-Request: {request}\n");
        commit(&self.git, &tree(&self.git, files), std::slice::from_ref(parent), &message)
    }
    pub fn snapshot(&self) -> String { self.run(&["for-each-ref", "--format=%(refname) %(objectname)"]) }
    pub fn log(&self) -> Option<Vec<u8>> { std::fs::read(oplog::oplog_path(&self.repo.path.join(".git"))).ok() }
    pub fn request_squash_from(&self, base: &Oid) -> SquashRequestAnswer {
        squash_request_with_commit_hooks(&self.git, &refs(), ZONE, REQUEST, REQUEST_REF, Some(base), ACTOR, None,
            &Receipts(&|_: &Path| false)).unwrap().answer
    }
    pub fn request_squash(&self) -> SquashRequestAnswer { self.request_squash_from(&self.base) }
    pub fn made(&self) -> Squash {
        match self.request_squash() {
            SquashRequestAnswer::Squashed(SquashAnswer::Made(s)) => s,
            other => panic!("expected Made: {other:?}"),
        }
    }
    pub fn zone_squash(&self) -> Squash {
        match squash_with_commit_hooks_settling(&self.git, &refs(), ZONE, ACTOR, None, &Receipts(&|_: &Path| false)).unwrap().answer {
            SquashAnswer::Made(s) => s,
            other => panic!("expected zone squash: {other:?}"),
        }
    }
    pub fn land(&self, squash: &Squash) -> BatchLandAnswer {
        land_batch_checked_settling(&self.git, &refs(), squash, ACTOR, Some(&REQUIRE_NONE), &Receipts(&|_: &Path| false))
            .map(require_evidence_done).unwrap()
    }
    pub fn publish(&self, integration: &Oid) {
        assert_eq!(publish_with_push_judged_recorded(&self.git, &refs(), ACTOR, true, false, Some(&REQUIRE_NONE))
            .map(require_publish_done).unwrap().answer, PublishAnswer::Published { origin: integration.clone() });
    }
    pub fn files(&self, oid: &Oid) -> Vec<String> {
        self.run(&["ls-tree", "--name-only", oid.as_str()]).lines().map(str::to_string).collect()
    }
}
