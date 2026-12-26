// codechi:test zit
use crate::{json::check, support::{raw, Fixture}};
use std::{fs, path::Path};
use wuji_api::GitRepo;

pub(crate) fn assert_worktree_listed(f: &Fixture, folder: &Path) {
    let worktrees = raw(&f.git, &["worktree", "list", "--porcelain"]);
    assert!(std::str::from_utf8(&worktrees).unwrap().lines()
        .filter_map(|line| line.strip_prefix("worktree "))
        .any(|listed| Path::new(listed) == folder));
}

#[test]
fn folder_widen_reports_a_deleted_wuji_folder() {
    let f = Fixture::plain();
    let folder = wuji_types::git_path(&fs::canonicalize(&f.root).unwrap()).join("gone-zone");
    let path = folder.to_str().unwrap();
    let made = f.command(f.git.repo(), &["--json", "--actor", "folder-gone-test"])
        .args(["folder", "zone", "core", path, "--start", f.base.as_str()]).output().unwrap();
    check(made, "folder", 0, "made");
    fs::remove_dir_all(&folder).unwrap();
    assert_worktree_listed(&f, &folder);

    let output = f.command(f.git.repo(), &["--json", "--actor", "folder-gone-test"])
        .args(["folder", "widen", path, "sub"]).output().unwrap();
    let report = check(output, "folder", 3, "folder-gone");
    assert_eq!(report.text("folder"), path);
    assert_eq!(report.text("owner"), "whoever gave the folder");
    assert!(report.text("next").contains("ccwuji disk lists the folders that stand"));
}

#[test]
fn folder_refresh_reports_a_deleted_wuji_folder() {
    let f = Fixture::plain();
    let folder = wuji_types::git_path(&fs::canonicalize(&f.root).unwrap()).join("gone-zone");
    let path = folder.to_str().unwrap();
    let made = f.command(f.git.repo(), &["--json", "--actor", "folder-gone-test"])
        .args(["folder", "zone", "core", path, "--start", f.base.as_str()]).output().unwrap();
    check(made, "folder", 0, "made");
    fs::remove_dir_all(&folder).unwrap();
    let output = f.command(f.git.repo(), &["--json", "--actor", "folder-gone-test"])
        .args(["folder", "refresh", path]).output().unwrap();
    let report = check(output, "folder", 3, "folder-gone");
    assert_eq!(report.text("folder"), path);
    assert_eq!(report.lines(), format!("no folder at {path}; nothing changed"));
}

#[test]
fn folder_restart_reports_a_deleted_wuji_folder() {
    let f = Fixture::plain();
    let folder = wuji_types::git_path(&fs::canonicalize(&f.root).unwrap()).join("gone-zone");
    let path = folder.to_str().unwrap();
    let made = f.command(f.git.repo(), &["--json", "--actor", "folder-gone-test"])
        .args(["folder", "zone", "core", path, "--start", f.base.as_str()]).output().unwrap();
    check(made, "folder", 0, "made");
    fs::remove_dir_all(&folder).unwrap();
    assert_worktree_listed(&f, &folder);

    let output = f.command(f.git.repo(), &["--json", "--actor", "folder-gone-test"])
        .args(["folder", "restart", "core", "--start", f.base.as_str()]).output().unwrap();
    let report = check(output, "folder", 3, "folder-gone");
    assert_eq!(report.text("folder"), path);
    assert_eq!(report.lines(), format!("no folder at {path}; nothing changed"));
    assert_eq!(report.text("owner"), "whoever gave the folder");
    assert!(report.text("next").contains("ccwuji disk lists the folders that stand"));
}
