// codechi:test rit
//! Partial squashes through the binary, with real git in a throwaway repository.
use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, Output, Stdio};

use crate::json::{check, Value};
use crate::support::{Config, ZoneConfig, write_fixture_config, CHILD_ENV};
use testkit::{raw_git, raw_git_output, RawGitOpts, TestRepo};

const ZONE: &str = "refs/heads/zone/a";
const SQUASH: &str = "refs/wuji/squash/a";
const USAGE: &str = "ccwuji squash <zone> [--fix <request> | --without <request>... | --only <request>] [--message <text>] --actor <name> [--key <operation key>] [--json]";

fn git(root: &Path, args: &[&str]) -> String {
    String::from_utf8(raw_git(root, args, &RawGitOpts::default()).stdout).unwrap().trim_end().to_string()
}

fn tip(root: &Path, name: &str) -> Option<String> {
    let out = raw_git_output(root, &["rev-parse", "-q", "--verify", name], &RawGitOpts::default());
    out.status.success().then(|| String::from_utf8(out.stdout).unwrap().trim_end().to_string())
}

fn refs(root: &Path) -> (Option<String>, String) {
    (tip(root, ZONE), git(root, &["for-each-ref", "refs/wuji/squash/"]))
}

fn repo() -> (TestRepo, PathBuf) {
    let repo = TestRepo::new().unwrap();
    let root = wuji_types::git_path(&repo.path.canonicalize().unwrap());
    write_fixture_config(&root, &Config {
        origin_branch: "main".into(), integration_branch: "integration".into(), remote: "origin".into(),
        zones: BTreeMap::from([("a".into(), ZoneConfig { paths: vec!["src/a".into()] })]),
        root_files: vec!["Cargo.toml".into()], build_dirs: vec![], cap_bytes: wuji_types::DEFAULT_SIZE_CAP,
        floor_bytes: 0, formatter: None,
    }).unwrap();
    fs::create_dir_all(root.join("src/a")).unwrap();
    fs::write(root.join("src/a/x"), "base\nsecond\nthird\n").unwrap();
    fs::write(root.join("Cargo.toml"), "[workspace]\n").unwrap();
    git(&root, &["add", "-A"]); git(&root, &["commit", "-qm", "first"]);
    git(&root, &["branch", "integration"]); git(&root, &["branch", "zone/a"]);
    (repo, root)
}

fn commit(root: &Path, request: &str, path: &str, text: &str) -> String {
    git(root, &["checkout", "-q", "zone/a"]);
    fs::write(root.join(path), text).unwrap();
    git(root, &["add", "-A"]);
    git(root, &["commit", "-q", "-m", &format!("work {request}"), "-m", &format!("Wuji-Request: {request}")]);
    let id = git(root, &["rev-parse", "HEAD"]);
    git(root, &["checkout", "-q", "main"]);
    id
}

fn ccwuji(root: &Path, args: &[&str]) -> Output {
    let tmp = crate::support::OwnDir::new();
    Command::new(env!("CARGO_BIN_EXE_ccwuji")).current_dir(root).env_clear().envs(CHILD_ENV)
        .env("PATH", std::env::var_os("PATH").unwrap()).env("HOME", root).env("USERPROFILE", root)
        .env("TMPDIR", &tmp.0).env("TMP", &tmp.0).env("TEMP", &tmp.0)
        .env("CODETEAM_SESSION", "squash-part-test").stdin(Stdio::null()).args(args).output().unwrap()
}

fn squash(root: &Path, args: &[&str]) -> Output {
    let mut all = vec!["--actor", "accept", "--json", "squash", "a"];
    all.extend_from_slice(args);
    ccwuji(root, &all)
}

fn tree(root: &Path, commit: &str) -> String {
    git(root, &["rev-parse", &format!("{commit}^{{tree}}")])
}

fn fix_case(moved: bool) {
    let (_repo, root) = repo();
    commit(&root, "r1", "src/a/x", "first\nsecond\nthird\n");
    if !moved { commit(&root, "r2", "src/a/y", "second request\n"); }
    let first = check(squash(&root, &[]), "squash", 0, "squashed");
    let before = tip(&root, SQUASH).unwrap();
    if moved { commit(&root, "r2", "src/a/y", "second request\n"); }
    let old = commit(&root, "r3", "src/a/z", "fix\n");
    let report = check(squash(&root, &["--fix", "r3"]), "squash", 0, "squashed");
    assert_eq!(report.text("change_id"), first.text("change_id"));
    assert!(report.lines().contains(&format!("folded r3 into {}", first.text("change_id"))));
    let new = tip(&root, ZONE).unwrap();
    assert_eq!(report.text("zone"), "a");
    if moved {
        assert!(report.object("zone_move").contains(&("old".into(), Value::Text(old.clone()))));
        assert!(report.object("zone_move").contains(&("new".into(), Value::Text(new.clone()))));
        assert_ne!(new, old);
        assert_eq!(tree(&root, &new), tree(&root, &old));
        assert!(report.lines().contains(&format!("zone/a moved from {old} to {new}: the fix now sits on the squash's source")));
        assert_eq!(report.strings("requests"), &["r1", "r3"]);
    } else {
        assert!(report.is_null("zone_move"));
        assert_eq!(new, old);
    }
    assert_ne!(tip(&root, SQUASH).unwrap(), before);
    assert_eq!(tip(&root, SQUASH).as_deref(), Some(report.text("commit")));
}

#[test] fn squash_part_fix_unmoved() { fix_case(false); }
#[test] fn squash_part_fix_reordered() { fix_case(true); }

fn without_case(moved: bool) {
    let (_repo, root) = repo();
    commit(&root, "r1", "src/a/x", "first\nsecond\nthird\n");
    let mut old = commit(&root, "r2", "src/a/y", "held\n");
    if moved { old = commit(&root, "r3", "src/a/z", "third request\n"); }
    let report = check(squash(&root, &["--without", "r2"]), "squash", 0, "squashed");
    assert!(report.lines().contains("held back r2"));
    let new = tip(&root, ZONE).unwrap();
    assert_eq!(report.text("zone"), "a");
    if moved {
        assert!(report.object("zone_move").contains(&("old".into(), Value::Text(old.clone()))));
        assert!(report.object("zone_move").contains(&("new".into(), Value::Text(new.clone()))));
        assert_ne!(new, old);
        assert_eq!(tree(&root, &new), tree(&root, &old));
        assert!(report.lines().contains(&format!("zone/a moved from {old} to {new}: the held work now sits above the squash's source")));
        assert_eq!(report.strings("requests"), &["r1", "r3"]);
    } else {
        assert!(report.is_null("zone_move"));
        assert_eq!(new, old);
        assert_eq!(report.strings("requests"), &["r1"]);
    }
    assert_eq!(tip(&root, SQUASH).as_deref(), Some(report.text("commit")));
}

#[test] fn squash_part_without_unmoved() { without_case(false); }
#[test] fn squash_part_without_reordered() { without_case(true); }

macro_rules! usage_rows {
    ($($name:ident => [$($arg:expr),*]),* $(,)?) => {$ (
        #[test] fn $name() {
            let (_repo, root) = repo();
            commit(&root, "r1", "src/a/x", "work\n");
            let before = refs(&root);
            let report = check(squash(&root, &[$($arg),*]), "squash", 2, "usage");
            assert!(report.text("next").contains(USAGE));
            assert_eq!(refs(&root), before);
        }
    )*};
}
usage_rows! {
    squash_part_usage_fix_and_without => ["--fix", "r1", "--without", "r2"],
    squash_part_usage_two_fixes => ["--fix", "r1", "--fix", "r2"],
    squash_part_usage_missing_fix => ["--fix"],
    squash_part_usage_missing_without => ["--without"],
}

fn refusal_case(kind: &str) {
    let (_repo, root) = repo();
    commit(&root, "r1", "src/a/x", "first\nsecond\nthird\n");
    if kind == "missing-fix" { check(squash(&root, &[]), "squash", 0, "squashed"); }
    if kind == "merge" {
        git(&root, &["branch", "side", "zone/a"]);
        commit(&root, "r2", "src/a/y", "zone\n");
        git(&root, &["checkout", "-q", "side"]);
        fs::write(root.join("src/a/z"), "side\n").unwrap();
        git(&root, &["add", "-A"]); git(&root, &["commit", "-qm", "side work"]);
        git(&root, &["checkout", "-q", "zone/a"]);
        git(&root, &["merge", "--no-ff", "-qm", "merge side", "side"]);
        git(&root, &["checkout", "-q", "main"]);
    }
    let before = refs(&root);
    let args = match kind {
        "missing-without" => ["--without", "rX"],
        "no-squash" => ["--fix", "r1"],
        "missing-fix" => ["--fix", "rX"],
        "merge" => ["--without", "r2"],
        _ => unreachable!(),
    };
    let report = check(squash(&root, &args), "squash", 3, "refused");
    let (line, next) = match kind {
        "missing-without" => ("no commit of zone a carries request rX, so it cannot be held back".to_string(),
            "name a request joined to zone a since origin, then repeat the same command"),
        "no-squash" => ("zone a has no squash out to fold the fix into: none, or the one there is published".to_string(),
            "ccwuji squash a --actor <name>"),
        "missing-fix" => ("no commit of zone a carries request rX: the fix has not joined the zone".to_string(),
            "ccwuji join in request rX's folder, then repeat the same command"),
        // The merge made last is zone/a's tip.
        "merge" => (format!("zone a holds merge commit {}, which cannot be moved as one change", before.0.as_deref().unwrap()),
            "ccwuji squash a --actor <name>"),
        _ => unreachable!(),
    };
    assert_eq!(report.strings("lines"), &[line, "nothing was moved".to_string()]);
    assert_eq!(report.text("next"), next);
    assert_eq!(refs(&root), before);
}

macro_rules! refusal_rows {
    ($($name:ident => $kind:expr),* $(,)?) => {$ (
        #[test] fn $name() { refusal_case($kind); }
    )*};
}
refusal_rows! {
    squash_part_refuse_missing_without => "missing-without",
    squash_part_refuse_no_squash => "no-squash",
    squash_part_refuse_missing_fix => "missing-fix",
    squash_part_refuse_merge => "merge",
}

#[test]
fn squash_part_reorder_conflict_names_dependency_and_moves_nothing() {
    let (_repo, root) = repo();
    commit(&root, "r1", "src/a/x", "one\nsecond\nthird\n");
    commit(&root, "r2", "src/a/x", "two\nsecond\nthird\n");
    let c3 = commit(&root, "r3", "src/a/x", "three\nsecond\nthird\n");
    let before = refs(&root);
    let report = check(squash(&root, &["--without", "r2"]), "squash", 1, "conflict");
    assert_eq!(report.text("request"), "r3");
    let lines = report.lines();
    for token in [&*c3, "r3", "src/a/x"] { assert!(lines.contains(token), "{token}: {lines}"); }
    assert!(report.text("next").contains("--without r2 --without r3"));
    assert_eq!(refs(&root), before);
}

fn lock_case(name: wuji_types::LockName) {
    let (_repo, root) = repo();
    commit(&root, "r1", "src/a/x", "first\nsecond\nthird\n");
    commit(&root, "r2", "src/a/y", "held\n");
    let holder = wuji_types::LockRecord { start: None, pid: std::process::id(), host: oplog_files::host_name().unwrap(), key: "squash-part-holder".into(), since: 123 };
    crate::support::join_wait(&root.join(".git"), 0);
    let held = crate::support::with_store(&root.join(".git"), |store| oplog::acquire_lock_in(store, &name, &holder)).unwrap();
    let before = refs(&root);
    let report = check(squash(&root, &["--without", "r2"]), "squash", 4, "busy");
    assert_eq!(report.number("holder_pid"), u64::from(holder.pid));
    assert_eq!(refs(&root), before);
    oplog::release_lock_in(oplog_files::Files::of_lock(&held.path).store(), &held).unwrap();
}

#[test] fn squash_part_land_lock_busy() { lock_case(wuji_types::LockName::Land); }
#[test] fn squash_part_join_lock_busy() { lock_case(wuji_types::LockName::Join("a".into())); }
