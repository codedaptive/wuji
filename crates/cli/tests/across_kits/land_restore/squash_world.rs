use super::support::git_out;
use crate::bisect_backup::fixture::NO_RECEIPTS;
use crate::support::{with_land_log, write_hook};
use gitio::Git;
use join::Join;
use land::{squash_with_commit_hooks_settling, would_merge_settling, would_merge_with_settling};
use std::path::{Path, PathBuf};
use testkit::TestRepo;
use wuji_system::System;
use wuji_types::{
    HookedCommitSquashError, LandError, LandRefs, Oid, Squash, SquashAnswer, SquashError, WouldMerge, WouldMergeWith,
    WUJI_CHANGE_ID_KEY,
};

pub const ZONE: &str = "land";
pub const SQUASH_REF: &str = "refs/wuji/squash/land";
pub const ACTOR: &str = "zit@host";

pub fn refs() -> LandRefs {
    LandRefs { origin_branch: "main".into(), integration_branch: "integration".into(), remote: "origin".into() }
}

pub fn oid(text: &str) -> Oid {
    Oid::parse(text).unwrap()
}

pub fn made(answer: SquashAnswer) -> Squash {
    match answer {
        SquashAnswer::Made(squash) => squash,
        other => panic!("expected Made, got {other:?}"),
    }
}

pub fn one_commit_zone() -> (Fixture, String) {
    let fx = Fixture::new();
    let z = fx.commit_on(&fx.base, &[("z", "zone\n")], "add z", Some("r1"));
    fx.set_branch("zone/land", &z);
    (fx, z)
}

pub struct Fixture {
    pub repo: TestRepo,
    pub base: String,
}

impl Fixture {
    pub fn new() -> Self {
        let mut fixture = Fixture { repo: TestRepo::new().unwrap(), base: String::new() };
        for (name, content) in [("base", "base\n"), ("f", "f\n")] {
            std::fs::write(fixture.path().join(name), content).unwrap();
            fixture.git(&["add", name]);
        }
        fixture.git(&["commit", "-q", "-m", "base"]);
        fixture.base = fixture.git(&["rev-parse", "HEAD"]);
        fixture.set_branch("integration", &fixture.base);
        fixture
    }

    pub fn path(&self) -> &Path {
        &self.repo.path
    }

    pub fn common(&self) -> PathBuf {
        self.path().join(".git")
    }

    pub fn land_git(&self) -> Git {
        Git::new(self.path())
    }

    pub fn squash(&self, zone: &str, message: Option<&str>) -> Result<SquashAnswer, HookedCommitSquashError> {
        let git = self.land_git();
        with_land_log(&git, |log| {
            let join = Join::new(&git, log, &System);
            squash_with_commit_hooks_settling(&git, log, &join, &refs(), zone, ACTOR, message, &NO_RECEIPTS)
        })
        .map(|settled| settled.answer)
    }

    pub fn merges(&self, squash: &Squash) -> Result<WouldMerge, SquashError> {
        let git = self.land_git();
        with_land_log(&git, |log| {
            would_merge_settling(&git, &Join::new(&git, log, &System), &refs(), squash, &NO_RECEIPTS)
        })
        .map(|settled| settled.answer)
    }

    pub fn merges_with(&self, squash: &Squash, with: &[Squash]) -> Result<WouldMergeWith, LandError> {
        let git = self.land_git();
        with_land_log(&git, |log| {
            would_merge_with_settling(&git, &Join::new(&git, log, &System), &refs(), squash, with, &NO_RECEIPTS)
        })
        .map(|settled| settled.answer)
    }

    pub fn install_hook(&self, name: &str, script: &str) {
        write_hook(&self.common(), name, script.as_bytes());
    }

    pub fn install_malformed_id_hook(&self, key: &str) {
        self.install_hook("commit-msg", &format!(
            "#!/bin/sh\nawk '/^{WUJI_CHANGE_ID_KEY}:/ {{ print \"{key}: zzz\" }} {{ print }}' \"$1\" > \"$1.tmp\"\nmv \"$1.tmp\" \"$1\"\n"
        ));
    }

    pub fn raw(&self, args: &[&str]) -> String {
        String::from_utf8(git_out(self.path(), args, None)).unwrap()
    }

    pub fn git(&self, args: &[&str]) -> String {
        self.raw(args).trim().to_string()
    }

    pub fn commit_on(&self, parent: &str, files: &[(&str, &str)], subject: &str, request: Option<&str>) -> String {
        self.git(&["checkout", "-q", "--detach", parent]);
        for (name, content) in files {
            std::fs::write(self.path().join(name), content).unwrap();
            self.git(&["add", name]);
        }
        match request {
            Some(request) => self.git(&["commit", "-q", "-m", subject, "-m", &format!("Wuji-Request: {request}")]),
            None => self.git(&["commit", "-q", "-m", subject]),
        };
        self.git(&["rev-parse", "HEAD"])
    }

    pub fn set_branch(&self, name: &str, commit: &str) {
        self.git(&["update-ref", &format!("refs/heads/{name}"), commit]);
    }

    pub fn ref_of(&self, refname: &str) -> Option<String> {
        let found = self.git(&["for-each-ref", "--format=%(objectname)", refname]);
        (!found.is_empty()).then_some(found)
    }

    pub fn message(&self, commit: &str) -> String {
        let object = self.raw(&["cat-file", "commit", commit]);
        object.split_once("\n\n").unwrap().1.to_string()
    }

    pub fn oplog(&self) -> Option<Vec<u8>> {
        std::fs::read(oplog_files::oplog_path(&self.common())).ok()
    }

    pub fn observe(&self) -> (String, Option<Vec<u8>>) {
        (self.raw(&["for-each-ref", "--format=%(refname) %(objectname)"]), self.oplog())
    }
}
