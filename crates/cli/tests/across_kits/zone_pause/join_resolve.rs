use super::fixture::{conflict, conflict_with_core, pause_path, paused, request_work};
use crate::{json::{self, check}, support::{raw, write}};
use std::fs;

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
    assert!(refused.text("next").contains(&format!("ccwuji resolve in {}", w.b.display())));
    assert!(refused.text("next").contains("then ccwuji join"));
    assert_eq!(w.tip("b"), old);
    let saved = w.s.f.git.read_ref("refs/heads/req/b/later").unwrap().unwrap();
    assert_ne!(saved, old);
    assert_ne!(w.s.f.git.merge_base(&saved, &old).unwrap(), Some(saved));
    let before_pause = fs::read(&pause).unwrap();
    let refs = raw(&w.s.f.git, &["for-each-ref", "--format=%(refname) %(objectname)"]);
    let with = check(w.s.f.command(&request, &["--json", "join", "--with", "core"]).output().unwrap(), "join", 3, "zone-paused");
    assert!(with.text("next").contains(&format!("ccwuji resolve in {}", w.b.display())));
    assert!(with.text("next").contains("then ccwuji join"));
    assert_eq!(raw(&w.s.f.git, &["for-each-ref", "--format=%(refname) %(objectname)"]), refs);
    assert_eq!(fs::read(&pause).unwrap(), before_pause);

    let first = json::read(w.s.command(&w.b, &["resolve"]).output().unwrap(), "resolve", 1);
    assert!(first.text("next").contains("ccwuji resolve"));
    let markers = fs::read_to_string(w.b.join("src/file")).unwrap();
    assert!(markers.contains("<<<<<<<"));
    assert!(markers.contains(">>>>>>>"));
    write(&w.b, "src/file", b"resolved change\n");
    let done = json::read(w.s.command(&w.b, &["resolve"]).output().unwrap(), "resolve", 0);
    assert!(done.text("next").contains("ccwuji status"));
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
    assert!(refused.text("next").contains("ccwuji folder refresh"));
    assert_eq!(fs::read(w.b.join("src/origin-only")).unwrap(), b"untracked obstruction\n");

    fs::remove_file(w.b.join("src/origin-only")).unwrap();
    let refresh = || w.s.f.command(&w.s.f.git.repo, &["--json", "--actor", "x", "folder", "refresh", w.b.to_str().unwrap()]).output().unwrap();
    let first = check(refresh(), "folder", 3, "folder-not-moved");
    assert!(first.lines().contains("src/file"));
    assert!(first.text("next").contains("put it back"));
    raw(&w.git(&w.b), &["checkout", "--", "src/file"]);
    json::read(refresh(), "folder", 0);
    assert_eq!(raw(&w.git(&w.b), &["write-tree"]), raw(&w.s.f.git, &["rev-parse", &format!("{tip}^{{tree}}") ]));
}
