// codechi:test rit
//! Publish refuses a behind or diverged remote without moving the landing; catch-up publishes only the behind case.
use std::{fs, path::PathBuf};

use gitio::Git;
use wuji_api::{GitObjects, GitRefs, GitRepo};
use wuji_types::Oid;
use crate::{json::{check, Report}, support::{raw, set_identity, write, Fixture, ZONE}};

const MAIN: &str = "refs/heads/main";
const INTEGRATION: &str = "refs/heads/integration";
const SQUASH: &str = "refs/wuji/squash/core";

struct Landing {
    f: Fixture,
    bare: Git,
    first: Oid,
    expected: Oid,
    landed: Oid,
    state: Vec<u8>,
}

impl Landing {
    fn new() -> Self {
        let f = Fixture::new();
        let bare_path = f.tmp.0.join("origin.git");
        raw(&f.git, &["init", "-q", "--bare", "--initial-branch=main", bare_path.to_str().unwrap()]);
        raw(&f.git, &["remote", "add", "origin", bare_path.to_str().unwrap()]);
        raw(&f.git, &["push", "-q", "origin", "refs/heads/main:refs/heads/main"]);
        let bare = Git::new(bare_path);
        let first = f.base.clone();
        raw(&f.git, &["checkout", "-q", "--detach"]);
        let expected = f.commit(&first, &[], "unpushed\n");
        raw(&f.git, &["update-ref", MAIN, expected.as_str()]);
        raw(&f.git, &["update-ref", INTEGRATION, expected.as_str()]);
        let zone = f.commit(&expected, &[("src/file", b"zone work\n")], "zone work\n");
        raw(&f.git, &["update-ref", ZONE, zone.as_str()]);
        let squash = check(
            f.command(f.git.repo(), &["--json", "--actor", "test", "squash", "core"]).output().unwrap(),
            "squash",
            0,
            "squashed",
        );
        let landed = Oid::parse(squash.text("commit")).unwrap();
        check(
            f.command(f.git.repo(), &["--json", "--actor", "test", "land", landed.as_str()]).output().unwrap(),
            "land",
            0,
            "landed",
        );
        assert_eq!(f.git.commit_info(&landed).unwrap().parents, vec![expected.clone()]);
        let state = fs::read(f.common.join("wuji/landing.json")).unwrap();
        Self { f, bare, first, expected, landed, state }
    }

    fn publish(&self, catch_up: bool, exit: i32, outcome: &str) -> Report {
        let mut command = self.f.command(self.f.git.repo(), &["--json", "--actor", "test", "publish"]);
        if catch_up { command.arg("--catch-up"); }
        check(command.output().unwrap(), "publish", exit, outcome)
    }

    fn unchanged(&self, found: &Oid) {
        assert_eq!(self.bare.read_ref(MAIN).unwrap().as_ref(), Some(found));
        assert_eq!(self.f.git.read_ref(MAIN).unwrap().as_ref(), Some(&self.expected));
        assert_eq!(self.f.git.read_ref(INTEGRATION).unwrap().as_ref(), Some(&self.landed));
        assert_eq!(self.f.git.read_ref(SQUASH).unwrap().as_ref(), Some(&self.landed));
        assert_eq!(fs::read(self.f.common.join("wuji/landing.json")).unwrap(), self.state);
    }

    fn refused(&self, report: &Report, found: &Oid) {
        assert_eq!(report.text("found"), found.as_str());
        assert_eq!(report.text("expected"), self.expected.as_str());
        assert!(!report.flag("pushed"));
        self.unchanged(found);
    }

    fn diverge(&self) -> Oid {
        let other: PathBuf = self.f.tmp.0.join("other");
        raw(&self.f.git, &["clone", "-q", self.bare.repo().to_str().unwrap(), other.to_str().unwrap()]);
        set_identity(&other);
        let git = Git::new(&other);
        write(&other, "remote.txt", b"remote work\n");
        raw(&git, &["add", "remote.txt"]);
        raw(&git, &["commit", "-qm", "remote work"]);
        raw(&git, &["push", "-q", "origin", "main"]);
        git.rev_parse("HEAD").unwrap().unwrap()
    }
}

#[test]
fn run_publish_catch_up_behind_refuses_then_publishes() {
    let s = Landing::new();
    s.refused(&s.publish(false, 3, "remote-behind"), &s.first);
    let report = s.publish(true, 0, "published");
    assert!(report.flag("pushed"));
    assert_eq!(report.text("origin"), s.landed.as_str());
    assert_eq!(s.bare.read_ref(MAIN).unwrap(), Some(s.landed.clone()));
}

#[test]
fn run_publish_catch_up_diverged_refuses_with_or_without_catch_up() {
    let s = Landing::new();
    let found = s.diverge();
    for catch_up in [false, true] {
        s.refused(&s.publish(catch_up, 3, "remote-diverged"), &found);
    }
}
