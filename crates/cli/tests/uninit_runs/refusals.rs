// codechi:test rit
use std::fs;
use crate::{json, support::{raw, Fixture}};
use super::uninit::{command, initialized, refuses, run};
use wuji_api::{GitRefs, GitRepo};

fn saved(f: &Fixture) {
    f.write("src/file", b"request work\n");
    run(f, &f.request, &["save", "Save work"], "save", 0, "saved");
}

#[test]
fn unjoined_request_is_not_removed() {
    let f = initialized();
    saved(&f);
    refuses(&f, &[&f.request, &f.zone], Some("req/core/task has work its zone does not hold"));
}

#[test]
fn unkept_attempt_is_not_removed() {
    let f = initialized();
    let tries = f.root.join("tries");
    run(&f, &f.request, &["folder", "attempts", "1", tries.to_str().unwrap()], "folder", 0, "made");
    let attempt = tries.join("try-1");
    fs::write(attempt.join("src/file"), b"attempt work\n").unwrap();
    run(&f, &attempt, &["save", "Save attempt"], "save", 0, "saved");
    refuses(&f, &[&f.request, &f.zone, &attempt], Some("try/core/task/1 has work its request does not hold"));
}

#[test]
fn joined_but_unlanded_zone_is_not_removed() {
    let f = initialized();
    saved(&f);
    run(&f, &f.request, &["join"], "join", 0, "joined");
    refuses(&f, &[&f.request, &f.zone], Some("zone/core has joined work that origin does not hold"));
}

#[test]
fn dropped_work_is_not_removed() {
    let f = initialized();
    saved(&f);
    run(&f, f.git.repo(), &["folder", "remove", f.request.to_str().unwrap(), "--drop"], "folder", 0, "dropped");
    let refs = String::from_utf8(raw(&f.git, &["for-each-ref", "--format=%(refname)", "refs/wuji/dropped/"])).unwrap();
    let dropped = refs.lines().find(|name| name.ends_with("/branch")).unwrap();
    refuses(&f, &[&f.zone], Some(&format!("{dropped} keeps a dropped request's work")));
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
    refuses(&f, &[&f.request, &f.zone], Some(&line));
    for (name, oid) in [("keep-request", tip), ("keep-zone", zone)] {
        raw(&f.git, &["-c", "core.hooksPath=/dev/null", "branch", name, oid.as_str()]);
    }
    for folder in [&f.request, &f.zone] {
        raw(&f.git, &["-C", folder.to_str().unwrap(), "restore", "--source=HEAD", "--staged", "--worktree", "src/file"]);
    }
    let report = refuses(&f, &[&f.request, &f.zone], Some(&line));
    assert_eq!(report.strings("lines"), &[line]);
    assert_eq!(report.text("next"), format!("cd {}, then ccwuji resolve", f.request.display()));
    assert_eq!(fs::read(state).unwrap(), before);
}
