// codechi:test rit
#[allow(dead_code)]
#[path = "../common/json.rs"]
mod json;
#[allow(dead_code)]
#[path = "../common/support/mod.rs"]
mod support;

use std::fs;
use std::path::Path;
use json::{check, Report};
use support::{raw, Fixture, ZONE};
use wuji_api::{GitRefs, GitRepo};

const REQUEST_REF: &str = "refs/wuji/request-squash/core/task";

fn run(f: &Fixture, cwd: &Path, words: &[&str], exit: i32, outcome: &str) -> Report {
    let mut command = f.command(cwd, &["--json", "--actor", "request-squash-test"]);
    check(command.args(words).output().unwrap(), words[0], exit, outcome)
}

fn refs(f: &Fixture) -> String {
    String::from_utf8(raw(&f.git, &["for-each-ref", "--format=%(refname) %(objectname)"])).unwrap()
}

fn setup() -> Fixture {
    let f = Fixture::plain();
    let zone = f.root.join("zone");
    let request = f.root.join("request");
    run(&f, f.git.repo(), &["folder", "zone", "core", zone.to_str().unwrap(), "--start", f.base.as_str()], 0, "made");
    let zone_commit = f.commit(&f.base, &[("src/zone-work", b"zone work\n")], "zone work\n\nWuji-Request: other\n");
    raw(&f.git, &["update-ref", ZONE, zone_commit.as_str()]);
    run(&f, f.git.repo(), &["squash", "core"], 0, "squashed");
    run(&f, f.git.repo(), &["folder", "request", "core", "task", request.to_str().unwrap(), "--paths", "src"], 0, "made");
    fs::write(request.join("src/file"), b"request work\n").unwrap();
    check(f.command(&request, &["--json", "save", "Save request work"]).output().unwrap(), "save", 0, "saved");
    f
}

fn squash(f: &Fixture) -> Report {
    run(f, f.git.repo(), &["squash", "core", "--only", "task"], 0, "squashed")
}

#[test]
fn request_squash_and_withdraw_leave_other_refs_untouched() {
    let f = setup();
    raw(&f.git, &["update-ref", "refs/heads/integration", f.base.as_str()]);
    let before = refs(&f);
    let made = squash(&f);
    assert_eq!(made.text("zone"), "core");
    assert_eq!(made.text("request"), "task");
    assert_eq!(made.text("ref"), REQUEST_REF);
    assert_eq!(made.text("source"), f.git.read_ref("refs/heads/req/core/task").unwrap().unwrap().as_str());
    assert_eq!(made.strings("requests"), &["task"]);
    assert!(made.lines().contains("squashed core/task alone at refs/wuji/request-squash/core/task"));
    assert_eq!(f.git.read_ref(REQUEST_REF).unwrap().unwrap().as_str(), made.text("commit"));
    let line = format!("{REQUEST_REF} {}\n", made.text("commit"));
    let squashed = refs(&f);
    assert_eq!(squashed.replace(&line, ""), before);
    let probe = ["would-merge", made.text("change_id")];
    run(&f, f.git.repo(), &probe, 0, "merges");
    assert_eq!(refs(&f), squashed);
    let withdrawn = run(&f, f.git.repo(), &["withdraw", "core", "--only", "task"], 0, "withdrawn");
    assert_eq!(withdrawn.text("withdrawn"), made.text("commit"));
    assert_eq!(withdrawn.text("change_id"), made.text("change_id"));
    assert_eq!(refs(&f), before);
    let gone = run(&f, f.git.repo(), &probe, 3, "refused");
    assert!(gone.lines().contains("no squash at refs/wuji/squash/* or refs/wuji/request-squash/*/* carries change ID"));
    assert_eq!(refs(&f), before);
    run(&f, f.git.repo(), &["withdraw", "core", "--only", "task"], 0, "nothing-to-withdraw");
    assert_eq!(refs(&f), before);
}

#[test]
fn request_squash_survives_missing_folder() {
    let f = setup();
    fs::remove_dir_all(f.root.join("request")).unwrap();
    let before = refs(&f);
    let made = squash(&f);
    assert_eq!(made.text("request"), "task");
    assert_eq!(made.text("ref"), REQUEST_REF);
    let line = format!("{REQUEST_REF} {}\n", made.text("commit"));
    assert_eq!(f.git.read_ref(REQUEST_REF).unwrap().unwrap().as_str(), made.text("commit"));
    assert_eq!(refs(&f).replace(&line, ""), before);
}

#[test]
fn request_squash_refuses_missing_record_without_moving_refs() {
    let f = setup();
    let before = refs(&f);
    let refused = run(&f, f.git.repo(), &["squash", "core", "--only", "missing"], 3, "refused");
    assert!(refused.strings("lines").iter().any(|line| line == "core/missing is not a request of zone core"));
    assert_eq!(refs(&f), before);
}

macro_rules! usage_rows {
    ($($name:ident => [$($word:expr),*]),* $(,)?) => {$ (
        #[test]
        fn $name() {
            let f = setup();
            let before = refs(&f);
            run(&f, f.git.repo(), &[$($word),*], 2, "usage");
            assert_eq!(refs(&f), before);
        }
    )*};
}

usage_rows! {
    usage_only_with_fix => ["squash", "core", "--only", "r1", "--fix", "r1"],
    usage_only_with_without => ["squash", "core", "--only", "r1", "--without", "r1"],
    usage_only_twice => ["squash", "core", "--only", "r1", "--only", "r1"],
    usage_squash_only_missing_name => ["squash", "core", "--only"],
    usage_withdraw_only_missing_name => ["withdraw", "core", "--only"],
    usage_withdraw_only_extra => ["withdraw", "core", "--only", "r1", "extra"],
}
