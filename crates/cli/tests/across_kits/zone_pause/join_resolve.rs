// codechi:test rit
use super::fixture::{conflict, conflict_with_core, pause_path, paused, request_work};
use crate::{json::{self, check}, support::{raw, write}};
use std::fs;
use wuji_api::{GitFolder, GitHistory, GitObjects, GitRefs, GitRepo};

#[test]
fn undo_refuses_when_its_joined_zone_is_paused() {
    let (w, tip, _) = conflict();
    let request = w.s.f.root.join("request-b-first");
    paused(&w);
    let pause = pause_path(&w);
    let before = fs::read(&pause).unwrap();
    let refs = raw(&w.s.f.git, &["for-each-ref", "--format=%(refname) %(objectname)"]);
    check(w.s.f.command(&request, &["--json", "undo"]).output().unwrap(), "undo", 3, "zone-paused");
    assert_eq!(w.tip("b"), tip);
    assert_eq!(raw(&w.s.f.git, &["for-each-ref", "--format=%(refname) %(objectname)"]), refs);
    assert_eq!(fs::read(pause).unwrap(), before);
}

#[test]
fn join_waits_for_zone_resolve_then_goes_on() {
    let (w, old, origin) = conflict();
    let request = request_work(&w);
    paused(&w);
    let pause = pause_path(&w);
    assert!(pause.exists());
    let refused = check(w.s.f.command(&request, &["--json", "join"]).output().unwrap(), "join", 3, "zone-paused");
    assert_eq!(refused.text("next"), format!("cd {}, then ccwuji resolve --actor <name>, then cd {}, then ccwuji join", w.b.display(), request.display()));
    assert_eq!(w.tip("b"), old);
    let saved = w.s.f.git.read_ref("refs/heads/req/b/later").unwrap().unwrap();
    assert_ne!(saved, old);
    assert_ne!(w.s.f.git.merge_base(&saved, &old).unwrap(), Some(saved));
    let before_pause = fs::read(&pause).unwrap();
    let refs = raw(&w.s.f.git, &["for-each-ref", "--format=%(refname) %(objectname)"]);
    let with = check(w.s.f.command(&request, &["--json", "join", "--with", "core"]).output().unwrap(), "join", 3, "zone-paused");
    assert_eq!(with.text("next"), format!("cd {}, then ccwuji resolve --actor <name>, then cd {}, then ccwuji join", w.b.display(), request.display()));
    assert_eq!(raw(&w.s.f.git, &["for-each-ref", "--format=%(refname) %(objectname)"]), refs);
    assert_eq!(fs::read(&pause).unwrap(), before_pause);

    let first = json::read(w.s.command(&w.b, &["resolve"]).output().unwrap(), "resolve", 1);
    assert_eq!(first.text("next"), "fix the files, then ccwuji resolve --actor <name>");
    let markers = fs::read_to_string(w.b.join("src/file")).unwrap();
    assert!(markers.contains("<<<<<<<"));
    assert!(markers.contains(">>>>>>>"));
    write(&w.b, "src/file", b"resolved change\n");
    let done = json::read(w.s.command(&w.b, &["resolve"]).output().unwrap(), "resolve", 0);
    assert_eq!(done.text("next"), "ccwuji status");
    let tip = w.tip("b");
    assert_ne!(tip, old);
    assert_eq!(w.s.f.git.merge_base(&origin, &tip).unwrap(), Some(origin));
    assert!(!pause.exists());
    assert_eq!(w.git(&w.b).rev_parse("HEAD").unwrap(), Some(tip.clone()));
    assert_eq!(w.s.f.git.index_tree(&w.b).unwrap(), w.s.f.git.commit_info(&tip).unwrap().tree);
    assert!(raw(&w.git(&w.b), &["status", "--porcelain"]).is_empty());
    let joined = json::read(w.s.f.command(&request, &["--json", "join"]).output().unwrap(), "join", 0);
    assert!(matches!(joined.text("outcome"), "joined" | "rebased"));
}

#[test]
fn resolve_failed_index_write_keeps_zone_move_and_restore_then_refresh_finishes() {
    let (w, old, origin) = conflict();
    paused(&w);
    json::read(w.s.f.command(&w.b, &["--json", "--actor", "x", "resolve"]).output().unwrap(), "resolve", 1);
    assert!(fs::read_to_string(w.b.join("src/file")).unwrap().contains("<<<<<<<"));
    write(&w.b, "src/file", b"resolved change\n");

    let lock = w.s.f.git.git_dir(&w.b).unwrap().join("index.lock");
    fs::write(&lock, b"").unwrap();
    let output = w.s.f.command(&w.b, &["--json", "--actor", "x", "resolve"]).output().unwrap();
    fs::remove_file(lock).unwrap();
    let failed = check(output, "resolve", 5, "folder-failed");
    let tip = w.tip("b");
    assert_ne!(tip, old);
    assert_eq!(w.s.f.git.merge_base(&origin, &tip).unwrap(), Some(origin));
    assert!(failed.lines().contains("its index is as the first run left it"));
    assert_eq!(failed.text("next"), format!(
        "git restore --staged --source={old} -- src/file, then ccwuji folder refresh {} --actor <name>",
        w.b.display()
    ));

    raw(&w.git(&w.b), &["restore", "--staged", &format!("--source={old}"), "--", "src/file"]);
    let refresh = || w.s.f.command(w.s.f.git.repo(), &["--json", "--actor", "x", "folder", "refresh", w.b.to_str().unwrap()]).output().unwrap();
    let first = check(refresh(), "folder", 3, "folder-not-moved");
    assert!(first.lines().contains("src/file"));
    assert_eq!(first.text("next"), format!(
        "move each path listed as in the way out of its zone folder, or put it back to that folder's index copy, and \
         leave the index as it is; then repeat the same command: ccwuji folder refresh {} --actor <name>",
        w.b.display()
    ));
    raw(&w.git(&w.b), &["checkout", "--", "src/file"]);
    json::read(refresh(), "folder", 0);
    assert_eq!(w.s.f.git.index_tree(&w.b).unwrap(), w.s.f.git.commit_info(&tip).unwrap().tree);
}

#[test]
fn resolve_refused_folder_move_resets_index_then_refresh_finishes() {
    let (w, old, origin) = conflict_with_core(&[
        ("src/file", b"published change\n"),
        ("src/origin-only", b"published file\n"),
    ]);
    paused(&w);
    let pause = pause_path(&w);
    assert!(pause.exists());
    json::read(w.s.f.command(&w.b, &["--json", "--actor", "x", "resolve"]).output().unwrap(), "resolve", 1);
    assert!(fs::read_to_string(w.b.join("src/file")).unwrap().contains("<<<<<<<"));
    write(&w.b, "src/file", b"resolved change\n");
    write(&w.b, "src/origin-only", b"untracked obstruction\n");

    let refused = check(w.s.f.command(&w.b, &["--json", "--actor", "x", "resolve"]).output().unwrap(), "resolve", 3, "folder-not-moved");
    let tip = w.tip("b");
    assert_ne!(tip, old);
    assert_eq!(w.s.f.git.merge_base(&origin, &tip).unwrap(), Some(origin));
    assert!(!pause.exists());
    assert_eq!(raw(&w.git(&w.b), &["write-tree"]), raw(&w.s.f.git, &["rev-parse", &format!("{old}^{{tree}}") ]));
    assert_eq!(refused.text("next"), format!(
        "move each path listed as in the way out of its zone folder, or put it back to that folder's index copy, and \
         leave the index as it is; then ccwuji folder refresh {} --actor <name> (the resolution stays in zone/b's \
         history, which ends at {tip})",
        w.b.display()
    ));
    assert_eq!(fs::read(w.b.join("src/origin-only")).unwrap(), b"untracked obstruction\n");

    fs::remove_file(w.b.join("src/origin-only")).unwrap();
    let refresh = || w.s.f.command(w.s.f.git.repo(), &["--json", "--actor", "x", "folder", "refresh", w.b.to_str().unwrap()]).output().unwrap();
    let first = check(refresh(), "folder", 3, "folder-not-moved");
    assert!(first.lines().contains("src/file"));
    assert_eq!(first.text("next"), format!(
        "move each path listed as in the way out of its zone folder, or put it back to that folder's index copy, and \
         leave the index as it is; then repeat the same command: ccwuji folder refresh {} --actor <name>",
        w.b.display()
    ));
    raw(&w.git(&w.b), &["checkout", "--", "src/file"]);
    json::read(refresh(), "folder", 0);
    assert_eq!(raw(&w.git(&w.b), &["write-tree"]), raw(&w.s.f.git, &["rev-parse", &format!("{tip}^{{tree}}") ]));
}
