// codechi:test rit
use std::{fs, path::{Path, PathBuf}};
use crate::{json, support::{raw, Fixture}};
use super::uninit::{command, initialized, run};
use wuji_api::{GitRefs, GitRepo};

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

fn refuses(f: &Fixture, paths: &[&Path], named: &str) -> json::Report {
    let refs = raw(&f.git, &["for-each-ref", "--format=%(refname) %(objectname)"]);
    let worktrees = raw(&f.git, &["worktree", "list", "--porcelain"]);
    let hooks = files(&f.common.join("hooks"));
    let before: Vec<_> = paths.iter().map(|path| files(path)).collect();
    let report = run(f, f.git.repo(), &["uninit"], "uninit", 3, "work-left");
    assert!(report.lines().contains(named), "{}", report.lines());
    assert_eq!(raw(&f.git, &["for-each-ref", "--format=%(refname) %(objectname)"]), refs);
    assert_eq!(raw(&f.git, &["worktree", "list", "--porcelain"]), worktrees);
    assert_eq!(files(&f.common.join("hooks")), hooks);
    assert_eq!(paths.iter().map(|path| files(path)).collect::<Vec<_>>(), before);
    assert!(f.common.join("wuji/config.json").exists());
    report
}

fn saved(f: &Fixture) {
    f.write("src/file", b"request work\n");
    run(f, &f.request, &["save", "Save work"], "save", 0, "saved");
}

#[test]
fn unjoined_request_is_not_removed() {
    let f = initialized();
    saved(&f);
    refuses(&f, &[&f.request, &f.zone], "req/core/task has work its zone does not hold");
}

#[test]
fn unkept_attempt_is_not_removed() {
    let f = initialized();
    let tries = f.root.join("tries");
    run(&f, &f.request, &["folder", "attempts", "1", tries.to_str().unwrap()], "folder", 0, "made");
    let attempt = tries.join("try-1");
    fs::write(attempt.join("src/file"), b"attempt work\n").unwrap();
    run(&f, &attempt, &["save", "Save attempt"], "save", 0, "saved");
    refuses(&f, &[&f.request, &f.zone, &attempt], "try/core/task/1 has work its request does not hold");
}

#[test]
fn joined_but_unlanded_zone_is_not_removed() {
    let f = initialized();
    saved(&f);
    run(&f, &f.request, &["join"], "join", 0, "joined");
    refuses(&f, &[&f.request, &f.zone], "zone/core has joined work that origin does not hold");
}

#[test]
fn dropped_work_is_not_removed() {
    let f = initialized();
    saved(&f);
    run(&f, f.git.repo(), &["folder", "remove", f.request.to_str().unwrap(), "--drop"], "folder", 0, "dropped");
    let refs = String::from_utf8(raw(&f.git, &["for-each-ref", "--format=%(refname)", "refs/wuji/dropped/"])).unwrap();
    let dropped = refs.lines().find(|name| name.ends_with("/branch")).unwrap();
    refuses(&f, &[&f.zone], &format!("{dropped} keeps a dropped request's work"));
}

#[test]
fn paused_join_is_not_removed() {
    let f = initialized();
    saved(&f);
    let zone = f.commit(&f.base, &[("src/file", b"zone work\n")], "zone work\n");
    raw(&f.git, &["-c", "core.hooksPath=/dev/null", "update-ref", "refs/heads/zone/core", zone.as_str()]);
    json::check(command(&f, &f.request, &["--json", "join"]), "join", 1, "conflicted");
    let state = f.git.git_dir(&f.request).unwrap().join("wuji-join.json");
    let before = fs::read(&state).unwrap();
    let tip = f.git.read_ref("refs/heads/req/core/task").unwrap().unwrap();
    let line = format!("a join is paused at commit {tip} with conflicted files: src/file in {}", f.request.display());
    refuses(&f, &[&f.request, &f.zone], &line);
    for (name, oid) in [("keep-request", tip), ("keep-zone", zone)] {
        raw(&f.git, &["-c", "core.hooksPath=/dev/null", "branch", name, oid.as_str()]);
    }
    for folder in [&f.request, &f.zone] {
        raw(&f.git, &["-C", folder.to_str().unwrap(), "restore", "--source=HEAD", "--staged", "--worktree", "src/file"]);
    }
    let report = refuses(&f, &[&f.request, &f.zone], &line);
    assert_eq!(report.strings("lines"), &[line]);
    assert_eq!(report.text("next"), format!("cd {}, then ccwuji resolve", f.request.display()));
    assert_eq!(fs::read(state).unwrap(), before);
}
