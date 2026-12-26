// codechi:test zit
use std::{fs, path::PathBuf};

use crate::support::{raw, Fixture};
use super::uninit::{initialized, refuses, run};
use wuji_api::GitRepo;

fn checkout(f: &Fixture) -> PathBuf {
    let path = f.root.join("checkout");
    run(f, f.git.repo(), &["folder", "new", path.to_str().unwrap(), "--parent", "main", "--branch", "work-x", "--paths", "src"], "folder", 0, "made");
    path
}

#[test]
fn gone_checkout_with_snapshot_work_refuses_then_removes_once_kept() {
    let f = initialized();
    let path = checkout(&f);
    let branch = raw(&f.git, &["rev-parse", "refs/heads/work-x"]);
    fs::write(path.join("src/file"), b"checkout snapshot work\n").unwrap();
    run(&f, &path, &["snapshot"], "snapshot", 0, "snapshotted");
    assert_eq!(raw(&f.git, &["rev-parse", "refs/heads/work-x"]), branch);
    let snapshot = raw(&f.git, &["rev-parse", "refs/wuji/checkout-snap/work-x"]);
    assert_ne!(raw(&f.git, &["rev-parse", "refs/wuji/checkout-snap/work-x^{tree}"]), raw(&f.git, &["rev-parse", "refs/heads/work-x^{tree}"]));
    fs::remove_dir_all(&path).unwrap();

    let report = refuses(&f, &[f.git.repo(), &f.request, &f.zone], None);
    assert_eq!(report.strings("lines"), &[format!("{} is gone, and its last snapshot refs/wuji/checkout-snap/work-x holds work its branch does not", path.display())]);
    assert_eq!(report.text("next"), "git branch <a name of yours> refs/wuji/checkout-snap/work-x");
    assert!(report.is_null("owner"));
    assert!(!path.exists());

    raw(&f.git, &["branch", "keep-snap", "refs/wuji/checkout-snap/work-x"]);
    run(&f, f.git.repo(), &["uninit"], "uninit", 0, "removed");
    let worktrees = raw(&f.git, &["worktree", "list", "--porcelain"]);
    assert!(!String::from_utf8_lossy(&worktrees).contains(path.to_str().unwrap()));
    assert_eq!(raw(&f.git, &["for-each-ref", "--format=%(refname)", "refs/wuji/"]), b"");
    assert_eq!(raw(&f.git, &["rev-parse", "refs/heads/work-x"]), branch);
    assert_eq!(raw(&f.git, &["rev-parse", "refs/heads/keep-snap"]), snapshot);
}

#[test]
fn present_checkout_with_unsaved_work_refuses() {
    let f = initialized();
    let path = checkout(&f);
    fs::write(path.join("src/file"), b"unsaved checkout work\n").unwrap();
    let report = refuses(&f, &[f.git.repo(), &f.request, &f.zone, &path], None);
    assert_eq!(report.strings("lines"), &[format!("{} has work that is not saved", path.display())]);
    assert_eq!(report.text("next"), format!("cd {}, then ccwuji save", path.display()));
    assert!(report.is_null("owner"));
}
