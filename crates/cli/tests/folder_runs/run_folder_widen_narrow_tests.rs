// codechi:test rit
use std::fs;
use crate::{json::{self, Value}, support::{Fixture, ZoneConfig}};
use wuji_api::GitRepo;

#[test]
fn adr47_widen_then_narrow_without_need() {
    let f = Fixture::plain();
    let mut config = f.init_args.clone();
    config.zones.insert("core".into(), ZoneConfig { paths: vec!["src".into()] });
    f.configure(&config);
    let request = f.root.join("request");
    let path = request.to_str().unwrap();
    let run = |words: &[&str]| f.command(f.git.repo(), &["--json", "--actor", "harness"]).args(words).output().unwrap();
    json::check(run(&["folder", "zone", "core", f.root.join("zone").to_str().unwrap(), "--start", f.base.as_str()]), "folder", 0, "made");
    json::check(run(&["folder", "request", "core", "task", path, "--paths", "src"]), "folder", 0, "made");
    let needs = f.common.join("wuji/needs.jsonl");
    let before = fs::read(&needs).ok();
    assert!(!request.join("sub/keep").exists());
    json::read(run(&["folder", "widen", path, "sub"]), "folder", 0);
    assert_eq!(fs::read(request.join("sub/keep")).unwrap(), b"keep\n");
    assert_eq!(fs::read(&needs).ok(), before);
    let stats = json::check(f.command(f.git.repo(), &["--json", "stats"]).output().unwrap(), "stats", 0, "counted");
    assert!(stats.object("total").contains(&("needs".to_string(), Value::Number(0))));
    let report = json::read(run(&["folder", "narrow", path]), "folder", 0);
    let mut paths = report.strings("paths").to_vec();
    paths.sort();
    assert_eq!(paths, ["src"]);
    assert!(!request.join("sub/keep").exists());
    assert_eq!(fs::read(&needs).ok(), before);
}

#[test]
fn adr47_widen_missing_path_changes_nothing() {
    let f = Fixture::new();
    let path = f.request.to_str().unwrap();
    let record_path = f.git.git_dir(&f.request).unwrap().join("wuji-folder.json");
    let before = fs::read(&record_path).unwrap();
    let index = crate::support::raw(&f.local(), &["ls-files", "--stage"]);
    let report = json::read(f.command(f.git.repo(), &["--json", "--actor", "harness", "folder", "widen", path, "not-in-repository"]).output().unwrap(), "folder", 3);
    assert!(report.lines().contains("not-in-repository"));
    assert_eq!(fs::read(record_path).unwrap(), before);
    assert_eq!(crate::support::raw(&f.local(), &["ls-files", "--stage"]), index);
    assert!(!f.request.join("not-in-repository").exists());
}

#[test]
fn widen_of_a_plain_worktree_is_not_a_folder_owned_by_whoever_gave_the_path() {
    let f = Fixture::plain();
    // A git worktree Wuji did not make: git finds it, but it holds no folder record.
    let worktree = f.root.join("plain-worktree");
    let path = worktree.to_str().unwrap();
    crate::support::raw(&f.git, &["worktree", "add", "-q", "--detach", path, f.base.as_str()]);
    let output =
        f.command(f.git.repo(), &["--json", "--actor", "harness", "folder", "widen", path, "src"]).output().unwrap();
    let report = json::check(output, "folder", 3, "not-a-folder");
    assert_eq!(report.text("owner"), "whoever gave the path");
    assert_eq!(report.text("next"), "give ccwuji folder widen a folder Wuji made");
}

#[test]
fn narrow_of_a_plain_worktree_is_not_a_folder_owned_by_whoever_gave_the_path() {
    let f = Fixture::plain();
    let worktree = f.root.join("plain-worktree");
    let path = worktree.to_str().unwrap();
    crate::support::raw(&f.git, &["worktree", "add", "-q", "--detach", path, f.base.as_str()]);
    let output =
        f.command(f.git.repo(), &["--json", "--actor", "harness", "folder", "narrow", path]).output().unwrap();
    let report = json::check(output, "folder", 3, "not-a-folder");
    assert_eq!(report.text("owner"), "whoever gave the path");
    assert_eq!(report.text("next"), "give ccwuji folder narrow a folder Wuji made");
}
