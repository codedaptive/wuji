use std::fs;

use crate::{json, require_none_rule::require_none_rule, support::{raw, Fixture, ZONE}};
use gitio::{Git, Oid};
use land::{LandRefs, SquashAnswer};
use oplog::{KillPidProbe, LockName};

const MAIN: &str = "refs/heads/main";
const INTEGRATION: &str = "refs/heads/integration";

fn setup() -> Fixture {
    let f = Fixture::new();
    raw(&f.git, &["checkout", "-q", "--detach"]);
    raw(&f.git, &["branch", "integration", f.base.as_str()]);
    let bare = f.root.join("origin.git");
    raw(&f.git, &["init", "-q", "--bare", "--initial-branch=main", bare.to_str().unwrap()]);
    raw(&f.git, &["remote", "add", "origin", bare.to_str().unwrap()]);
    raw(&f.git, &["push", "-q", "origin", "refs/heads/main:refs/heads/main"]);
    f
}

fn hotfix_rule(f: &Fixture, names: &str) {
    evidence_rule(f, "", names);
}

fn evidence_rule(f: &Fixture, publish: &str, hotfix: &str) {
    let path = f.common.join("wuji/config.json");
    let mut config = fs::read_to_string(&path).unwrap();
    let start = config.find("\"evidence\":{").unwrap();
    let end = start + config[start..].find('}').unwrap() + 1;
    config.replace_range(start..end, &format!("\"evidence\":{{\"land\":[],\"publish\":[{publish}],\"hotfix\":[{hotfix}]}}"));
    fs::write(path, config).unwrap();
}

fn commit(f: &Fixture, parent: &Oid, file: &str) -> Oid {
    f.commit(parent, &[(file, b"hotfix work\n")], "hotfix\n")
}

fn remote(f: &Fixture) -> Oid {
    Git::new(f.root.join("origin.git")).read_ref(MAIN).unwrap().unwrap()
}

fn publish(f: &Fixture, tip: &Oid, no_push: bool, exit: i32) -> json::Report {
    let mut args = vec!["--json", "--actor", "test", "publish-hotfix", tip.as_str()];
    if no_push { args.push("--no-push"); }
    json::read(f.command(&f.git.repo, &args).output().unwrap(), "publish-hotfix", exit)
}

fn published(no_push: bool) {
    let f = setup();
    let folder = f.root.join("integration-folder");
    raw(&f.git, &["worktree", "add", "-q", folder.to_str().unwrap(), "integration"]);
    let tip = commit(&f, &f.base, "src/hotfix");
    hotfix_rule(&f, "");
    let report = publish(&f, &tip, no_push, 0);
    assert_eq!(report.flag("pushed"), !no_push);
    assert!(report.flag("integration_followed"));
    assert_eq!(f.git.read_ref(MAIN).unwrap(), Some(tip.clone()));
    assert_eq!(f.git.read_ref(INTEGRATION).unwrap(), Some(tip.clone()));
    assert_eq!(remote(&f), if no_push { f.base.clone() } else { tip.clone() });
    assert_eq!(fs::read(folder.join("src/hotfix")).unwrap(), b"hotfix work\n");
}

macro_rules! published_rows {
    ($($name:ident: $no_push:expr),* $(,)?) => { $(
        #[test] fn $name() { published($no_push); }
    )* };
}
published_rows! { hotfix_push: false, hotfix_no_push: true }

#[test]
fn hotfix_landing_in_flight_stays() {
    let f = setup();
    let zone = commit(&f, &f.base, "src/zone");
    raw(&f.git, &["update-ref", ZONE, zone.as_str()]);
    let refs = LandRefs { origin_branch: "main".into(), integration_branch: "integration".into(), remote: "origin".into() };
    oplog::with_lock(&f.git, &f.common, &LockName::Land, "setup", &KillPidProbe, || {
        oplog::recover(&f.git, &f.common).unwrap();
        let SquashAnswer::Made(squash) = land::squash_with_commit_hooks(&f.git, &refs, "core", "setup", None).unwrap() else { panic!("no squash") };
        land::land_batch_checked(&f.git, &refs, &squash, "setup", Some(&require_none_rule())).unwrap();
        Ok::<_, std::io::Error>(())
    }).unwrap();
    let integration = f.git.read_ref(INTEGRATION).unwrap();
    let state = fs::read(f.common.join("wuji/landing.json")).unwrap();
    let tip = commit(&f, &f.base, "src/hotfix");
    hotfix_rule(&f, "");
    let report = publish(&f, &tip, false, 0);
    assert!(report.flag("pushed"));
    assert!(!report.flag("integration_followed"));
    assert!(report.lines().contains("the landing in flight stays; its publish will land it again on the new origin"));
    assert_eq!(f.git.read_ref(MAIN).unwrap(), Some(tip.clone()));
    assert_eq!(remote(&f), tip);
    assert_eq!(f.git.read_ref(INTEGRATION).unwrap(), integration);
    assert_eq!(fs::read(f.common.join("wuji/landing.json")).unwrap(), state);
}

#[test]
fn hotfix_not_on_origin_moves_nothing() {
    let f = setup();
    let parent = commit(&f, &f.base, "src/parent");
    let tip = commit(&f, &parent, "src/hotfix");
    hotfix_rule(&f, "");
    let report = publish(&f, &tip, false, 3);
    assert!(report.lines().contains(parent.as_str()));
    assert!(report.lines().contains(f.base.as_str()));
    assert_eq!(f.git.read_ref(MAIN).unwrap(), Some(f.base.clone()));
    assert_eq!(f.git.read_ref(INTEGRATION).unwrap(), Some(f.base.clone()));
    assert_eq!(remote(&f), f.base);
}

#[test]
fn hotfix_no_rule_moves_nothing() {
    let f = setup();
    let tip = commit(&f, &f.base, "src/hotfix");
    let path = f.common.join("wuji/config.json");
    let mut config = fs::read_to_string(&path).unwrap();
    let start = config.find("\"evidence\":{").unwrap();
    let end = start + config[start..].find('}').unwrap() + 1;
    config.replace_range(start..end, "\"evidence\":{\"land\":[],\"publish\":[]}");
    fs::write(path, config).unwrap();
    let report = publish(&f, &tip, false, 3);
    assert!(report.text("next").contains("--require-hotfix"));
    assert_eq!(f.git.read_ref(MAIN).unwrap(), Some(f.base.clone()));
    assert_eq!(f.git.read_ref(INTEGRATION).unwrap(), Some(f.base.clone()));
    assert_eq!(remote(&f), f.base);
}

#[test]
fn hotfix_missing_evidence_moves_nothing() {
    let f = setup();
    let tip = commit(&f, &f.base, "src/hotfix");
    hotfix_rule(&f, "\"security\"");
    let report = publish(&f, &tip, false, 3);
    assert!(report.lines().contains("security"));
    assert_eq!(f.git.read_ref(MAIN).unwrap(), Some(f.base.clone()));
    assert_eq!(f.git.read_ref(INTEGRATION).unwrap(), Some(f.base.clone()));
    assert_eq!(remote(&f), f.base);
}

#[test]
fn hotfix_remote_moved_catches_up_without_backing_out() {
    let f = setup();
    let tip = commit(&f, &f.base, "src/hotfix");
    let found = commit(&f, &f.base, "src/other");
    raw(&f.git, &["push", "-q", "origin", &format!("{found}:refs/heads/main")]);
    hotfix_rule(&f, "");
    let report = publish(&f, &tip, false, 3);
    assert!(report.lines().contains(found.as_str()));
    assert!(report.text("next").contains(found.as_str()));
    assert_eq!(f.git.read_ref(MAIN).unwrap(), Some(found.clone()));
    assert_eq!(remote(&f), found);
}

#[test]
fn hotfix_remote_moved_without_evidence_moves_nothing() {
    let f = setup();
    let tip = commit(&f, &f.base, "src/hotfix");
    let found = commit(&f, &f.base, "src/other");
    raw(&f.git, &["push", "-q", "origin", &format!("{found}:refs/heads/main")]);
    evidence_rule(&f, "\"proof\"", "\"security\"");
    let args = ["--json", "--actor", "test", "evidence", "add", "security", tip.as_str()];
    json::read(f.command(&f.git.repo, &args).output().unwrap(), "evidence", 0);
    let report = publish(&f, &tip, false, 3);
    assert_eq!(report.text("outcome"), "origin-unevidenced");
    assert_eq!(report.strings("missing"), ["proof".to_string()]);
    assert!(report.lines().contains(found.as_str()));
    assert_eq!(f.git.read_ref(MAIN).unwrap(), Some(f.base.clone()));
    assert_eq!(f.git.read_ref(INTEGRATION).unwrap(), Some(f.base.clone()));
    assert_eq!(remote(&f), found);
}

fn init_hotfix(rule: &[&str], expected: &str) {
    let f = Fixture::new();
    let mut args = vec!["--json", "--actor", "test", "init", "--", "--replace", "--origin", "main", "--integration", "integration", "--remote", "origin", "--zone", "core=src,sub"];
    args.extend_from_slice(rule);
    json::read(f.command(&f.git.repo, &args).output().unwrap(), "init", 0);
    let config = fs::read_to_string(f.common.join("wuji/config.json")).unwrap();
    assert!(config.contains(expected), "{config}");
}

#[test]
fn init_hotfix_repeatable_names() {
    init_hotfix(
        &["--require-publish", "proof", "--require-hotfix", "security", "--require-hotfix", "tests"],
        "\"hotfix\":[\"security\",\"tests\"]",
    );
}

#[test]
fn init_hotfix_require_none() {
    init_hotfix(&["--require-none"], "\"hotfix\":[]");
}
