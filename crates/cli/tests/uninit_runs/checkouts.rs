// codechi:test zit
use std::{fs, path::{Path, PathBuf}};

use crate::{json, support::{raw, Fixture}};
use super::uninit::{initialized, run};
use wuji_api::GitRepo;

fn files(root: &Path) -> Vec<(PathBuf, Vec<u8>)> {
    fn visit(root: &Path, dir: &Path, out: &mut Vec<(PathBuf, Vec<u8>)>) {
        for entry in fs::read_dir(dir).unwrap() {
            let path = entry.unwrap().path();
            if path.file_name().unwrap() == ".git" { continue; }
            if path.is_dir() { visit(root, &path, out); }
            else { out.push((path.strip_prefix(root).unwrap().into(), fs::read(path).unwrap())); }
        }
    }
    let mut result = Vec::new();
    if root.exists() { visit(root, root, &mut result); }
    result.sort();
    result
}

fn checkout(f: &Fixture) -> PathBuf {
    let path = f.root.join("checkout");
    run(f, f.git.repo(), &["folder", "new", path.to_str().unwrap(), "--parent", "main", "--branch", "work-x", "--paths", "src"], "folder", 0, "made");
    path
}

fn refuses(f: &Fixture, paths: &[&Path]) -> json::Report {
    let refs = raw(&f.git, &["for-each-ref", "--format=%(refname) %(objectname)"]);
    let worktrees = raw(&f.git, &["worktree", "list", "--porcelain"]);
    let hooks = files(&f.common.join("hooks"));
    let before: Vec<_> = paths.iter().map(|path| files(path)).collect();
    let config = fs::read(f.common.join("wuji/config.json")).unwrap();
    let report = run(f, f.git.repo(), &["uninit"], "uninit", 3, "work-left");
    assert_eq!(raw(&f.git, &["for-each-ref", "--format=%(refname) %(objectname)"]), refs);
    assert_eq!(raw(&f.git, &["worktree", "list", "--porcelain"]), worktrees);
    assert_eq!(files(&f.common.join("hooks")), hooks);
    assert_eq!(paths.iter().map(|path| files(path)).collect::<Vec<_>>(), before);
    assert_eq!(fs::read(f.common.join("wuji/config.json")).unwrap(), config);
    report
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

    let report = refuses(&f, &[f.git.repo(), &f.request, &f.zone]);
    assert_eq!(report.strings("lines"), &[format!("{} is gone, and its last snapshot refs/wuji/checkout-snap/work-x holds work its branch does not", path.display())]);
    assert_eq!(report.text("next"), "git branch <a name of yours> refs/wuji/checkout-snap/work-x");
    assert!(report.is_null("owner"));
    assert!(!path.exists());

    raw(&f.git, &["branch", "keep-snap", "refs/wuji/checkout-snap/work-x"]);
    run(&f, f.git.repo(), &["uninit"], "uninit", 0, "removed");
    assert_eq!(raw(&f.git, &["for-each-ref", "--format=%(refname)", "refs/wuji/"]), b"");
    assert_eq!(raw(&f.git, &["rev-parse", "refs/heads/work-x"]), branch);
    assert_eq!(raw(&f.git, &["rev-parse", "refs/heads/keep-snap"]), snapshot);
}

#[test]
fn present_checkout_with_unsaved_work_refuses() {
    let f = initialized();
    let path = checkout(&f);
    fs::write(path.join("src/file"), b"unsaved checkout work\n").unwrap();
    let report = refuses(&f, &[f.git.repo(), &f.request, &f.zone, &path]);
    assert_eq!(report.strings("lines"), &[format!("{} has work that is not saved", path.display())]);
    assert_eq!(report.text("next"), format!("cd {}, then ccwuji save", path.display()));
    assert!(report.is_null("owner"));
}
