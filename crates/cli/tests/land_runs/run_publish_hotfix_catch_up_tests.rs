// codechi:test rit
use std::fs;

use gitio::Git;
use wuji_api::{GitRefs, GitRepo};
use wuji_types::Oid;
use crate::{json, support::{raw, set_identity, write, Fixture}};

const MAIN: &str = "refs/heads/main";
const INTEGRATION: &str = "refs/heads/integration";

struct Hotfix {
    f: Fixture,
    bare: Git,
    first: Oid,
    origin: Oid,
    tip: Oid,
}

impl Hotfix {
    fn new() -> Self {
        let f = Fixture::new();
        let path = f.tmp.0.join("origin.git");
        raw(&f.git, &["init", "-q", "--bare", "--initial-branch=main", path.to_str().unwrap()]);
        raw(&f.git, &["remote", "add", "origin", path.to_str().unwrap()]);
        raw(&f.git, &["push", "-q", "origin", "refs/heads/main:refs/heads/main"]);
        let bare = Git::new(path);
        let first = f.base.clone();
        raw(&f.git, &["checkout", "-q", "--detach"]);
        let origin = f.commit(&first, &[("src/unpushed", b"local\n")], "unpushed\n");
        raw(&f.git, &["update-ref", MAIN, origin.as_str()]);
        raw(&f.git, &["update-ref", INTEGRATION, origin.as_str()]);
        let tip = f.commit(&origin, &[("src/hotfix", b"fix\n")], "hotfix\n");
        let config = f.common.join("wuji/config.json");
        let mut text = fs::read_to_string(&config).unwrap();
        let start = text.find("\"evidence\":{").unwrap();
        let end = start + text[start..].find('}').unwrap() + 1;
        text.replace_range(start..end, "\"evidence\":{\"land\":[],\"publish\":[],\"hotfix\":[]}");
        fs::write(config, text).unwrap();
        Self { f, bare, first, origin, tip }
    }

    fn diverge(&self) -> Oid {
        let other = self.f.tmp.0.join("other");
        raw(&self.f.git, &["clone", "-q", self.bare.repo().to_str().unwrap(), other.to_str().unwrap()]);
        set_identity(&other);
        let git = Git::new(&other);
        write(&other, "remote.txt", b"remote\n");
        raw(&git, &["add", "remote.txt"]);
        raw(&git, &["commit", "-qm", "remote work"]);
        raw(&git, &["push", "-q", "origin", "main"]);
        git.rev_parse("HEAD").unwrap().unwrap()
    }

    fn run(&self, catch_up: bool, exit: i32, outcome: &str) -> json::Report {
        let mut args = vec!["--json", "--actor", "test", "publish-hotfix", self.tip.as_str()];
        if catch_up { args.push("--catch-up"); }
        json::check(self.f.command(self.f.git.repo(), &args).output().unwrap(), "publish-hotfix", exit, outcome)
    }

    fn unchanged(&self, found: &Oid, report: &json::Report) {
        assert_eq!(report.text("found"), found.as_str());
        assert_eq!(report.text("expected"), self.origin.as_str());
        assert!(!report.flag("pushed"));
        assert_eq!(self.bare.read_ref(MAIN).unwrap().as_ref(), Some(found));
        assert_eq!(self.f.git.read_ref(MAIN).unwrap().as_ref(), Some(&self.origin));
        assert_eq!(self.f.git.read_ref(INTEGRATION).unwrap().as_ref(), Some(&self.origin));
    }
}

fn behind(catch_up: bool) {
    let s = Hotfix::new();
    if catch_up {
        let report = s.run(true, 0, "published");
        assert!(report.flag("pushed"));
        assert_eq!(s.bare.read_ref(MAIN).unwrap(), Some(s.tip.clone()));
    } else {
        let report = s.run(false, 3, "remote-behind");
        s.unchanged(&s.first, &report);
        assert!(report.text("next").contains(&format!("publish-hotfix {} --catch-up", s.tip)));
    }
}

fn diverged(catch_up: bool) {
    let s = Hotfix::new();
    let found = s.diverge();
    let report = s.run(catch_up, 3, "remote-diverged");
    s.unchanged(&found, &report);
}

macro_rules! rows {
    ($($name:ident: $case:ident($catch_up:expr)),* $(,)?) => { $(
        #[test] fn $name() { $case($catch_up); }
    )* };
}
rows! {
    behind_without_catch_up: behind(false),
    behind_with_catch_up: behind(true),
    diverged_without_catch_up: diverged(false),
    diverged_with_catch_up: diverged(true),
}
