use gitio::{Git, Oid};
use join::Receipts;
use land::{
    squash_part_with_commit_hooks_settling, squash_with_commit_hooks_settling, LandRefs, Squash, SquashAnswer, SquashPart,
    SquashPartAnswer,
};
use std::path::Path;
use testkit::{raw_git, RawGitOpts, TestRepo};

pub const ZONE: &str = "land";
pub const ZONE_REF: &str = "refs/heads/zone/land";
pub const SQUASH_REF: &str = "refs/wuji/squash/land";
pub const ACTOR: &str = "zit@host";

pub fn refs() -> LandRefs {
    LandRefs { origin_branch: "main".into(), integration_branch: "integration".into(), remote: "origin".into() }
}
pub fn oid(text: &str) -> Oid { Oid::parse(text).unwrap() }
pub fn without(names: &[&str]) -> SquashPart { SquashPart::Without { requests: names.iter().map(|s| (*s).into()).collect() } }
pub fn fix(name: &str) -> SquashPart { SquashPart::Fix { request: name.into() } }

pub struct Fixture { pub repo: TestRepo, pub base: String }
impl Fixture {
    pub fn new() -> Self {
        let repo = TestRepo::new().unwrap();
        let fx = Self { repo, base: String::new() };
        std::fs::write(fx.repo.path.join("base"), "base\n").unwrap();
        fx.git(&["add", "base"]);
        fx.git(&["commit", "-q", "-m", "base"]);
        let base = fx.git(&["rev-parse", "HEAD"]);
        fx.set_ref("refs/heads/integration", &base);
        fx.set_ref(ZONE_REF, &base);
        Self { base, ..fx }
    }
    pub fn git(&self, args: &[&str]) -> String {
        String::from_utf8(raw_git(&self.repo.path, args, &RawGitOpts::default()).stdout).unwrap().trim().to_string()
    }
    pub fn land_git(&self) -> Git { Git::new(&self.repo.path) }
    pub fn set_ref(&self, name: &str, value: &str) { self.git(&["update-ref", name, value]); }
    pub fn commit(&self, parent: &str, file: &str, content: &str, request: &str) -> String {
        self.git(&["checkout", "-q", "--detach", parent]);
        std::fs::write(self.repo.path.join(file), content).unwrap();
        self.git(&["add", file]);
        self.git(&["commit", "-q", "-m", request, "-m", &format!("Wuji-Request: {request}")]);
        self.git(&["rev-parse", "HEAD"])
    }
    pub fn refs_snapshot(&self) -> String { self.git(&["for-each-ref", "--format=%(refname) %(objectname)"]) }
    pub fn oplog(&self) -> Option<Vec<u8>> { std::fs::read(oplog::oplog_path(&self.repo.path.join(".git"))).ok() }
    pub fn ref_of(&self, name: &str) -> String { self.git(&["rev-parse", name]) }
    pub fn files(&self, commit: &str) -> Vec<String> { self.git(&["ls-tree", "--name-only", commit]).lines().map(str::to_string).collect() }
    pub fn part(&self, part: &SquashPart) -> SquashPartAnswer {
        squash_part_with_commit_hooks_settling(&self.land_git(), &refs(), ZONE, part, ACTOR, None, &Receipts(&|_: &Path| false))
            .unwrap()
            .answer
    }
    pub fn squash(&self) -> Squash {
        match squash_with_commit_hooks_settling(&self.land_git(), &refs(), ZONE, ACTOR, None, &Receipts(&|_: &Path| false))
            .unwrap()
            .answer
        {
            SquashAnswer::Made(s) => s,
            other => panic!("expected Made: {other:?}"),
        }
    }
}
pub fn made(answer: SquashPartAnswer) -> Squash {
    match answer { SquashPartAnswer::Squashed(SquashAnswer::Made(s)) => s, other => panic!("expected Made: {other:?}") }
}
