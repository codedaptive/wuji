// codechi:test rit
//! Resolving paused zone replays in real linked worktrees.

use crate::fixture::{deleted, done_moves, land_and_publish, made, record_ref, refs, replayed_chain, zone, Fixture, ACTOR, A2_FILES, B_FILES, C_FILES, PUBLISHED, PUBLISHED_FILES};
use crate::plain_git::{commit, plain, tree};
use gitio::Oid;
use join::Receipts;
use wuji_system::System;
use land::{after_publish_pausing, pause_zone_replay, resolve_zone_replay, ZoneMove, ZoneReplayPause, ZoneResolveError, ZoneResolved};
use oplog::RefMove;
use std::path::{Path, PathBuf};

fn linked(fx: &Fixture, pause: &ZoneReplayPause) -> (PathBuf, PathBuf) {
    let folder = fx.git.repo.join("linked");
    plain(&fx.git.repo, &["worktree", "add", "--detach", folder.to_str().unwrap(), pause.tip.as_str()], &[]);
    let state = pause_zone_replay(&fx.git, &folder, pause).unwrap();
    (folder, state)
}

fn folder_tree(folder: &Path) -> Oid {
    plain(folder, &["add", "-A"], &[]);
    let out = plain(folder, &["write-tree"], &[]);
    Oid::parse(std::str::from_utf8(&out).unwrap().trim()).unwrap()
}

fn write_markers(fx: &Fixture, folder: &Path, tree: &Oid, path: &str) {
    let answer = resolve_zone_replay(&fx.git, &System, folder, tree, ACTOR, &Receipts(&|_: &Path| false), &[]).unwrap();
    assert!(answer.settled.is_empty());
    assert_eq!(answer.answer, ZoneResolved::FilesWritten {
        written: vec![PathBuf::from(path)], skipped: vec![], gitlinks: vec![],
    });
    let text = std::fs::read_to_string(folder.join(path)).unwrap();
    assert!(text.contains("<<<<<<<") && text.contains("=======") && text.contains(">>>>>>>"), "{text}");
}

fn moved(answer: ZoneResolved, name: &str, old: &Oid) -> (Oid, Oid) {
    let ZoneResolved::Moved { zone_move: ZoneMove::Moved { zone, old: actual_old, new, rebase }, folder_tree } = answer else {
        panic!("expected moved: {answer:?}");
    };
    assert_eq!((zone.as_str(), &actual_old, rebase), (name, old, vec![]));
    (new, folder_tree)
}

#[test]
fn resolve_writes_markers_refuses_them_then_moves_and_records_every_commit() {
    let fx = Fixture::new();
    fx.join_onto(PUBLISHED, &fx.base, &PUBLISHED_FILES, "published work");
    let first = fx.join_onto("c", &fx.base, &B_FILES, "first");
    let second = fx.join_onto("c", &first, &[("a.txt", "one\ntwo-c\nthree\n"), ("b.txt", "b\n")], "second");
    let tip = fx.join_onto("c", &second, &[("a.txt", "one\ntwo-c\nthree\n"), ("b.txt", "b\n"), ("later.txt", "later\n")], "third");
    let origin = fx.publish();
    let (_, pauses) = after_publish_pausing(&fx.git, &refs(), &zone(PUBLISHED, vec![]), &[zone("c", vec![])], ACTOR, &Receipts(&|_: &Path| false)).unwrap();
    let [pause] = pauses.as_slice() else { panic!("expected one pause: {pauses:?}") };
    let (folder, state) = linked(&fx, pause);
    let before = done_moves(&fx);
    let original_tree = fx.git.commit_info(&tip).unwrap().tree;
    write_markers(&fx, &folder, &original_tree, "a.txt");
    assert_eq!(fx.branch("zone/c"), tip);
    assert_eq!(done_moves(&fx), before);
    let error = resolve_zone_replay(&fx.git, &System, &folder, &original_tree, ACTOR, &Receipts(&|_: &Path| false), &[]).unwrap_err();
    let ZoneResolveError::StillMarked { files } = error else { panic!("expected StillMarked: {error:?}") };
    assert_eq!(files.len(), 1);
    assert_eq!(files[0].path, PathBuf::from("a.txt"));
    assert!(!files[0].lines.is_empty());
    assert_eq!(fx.branch("zone/c"), tip);
    assert!(state.exists());

    std::fs::write(folder.join("a.txt"), "one\nresolved\nthree\n").unwrap();
    let tree = folder_tree(&folder);
    let answer = resolve_zone_replay(&fx.git, &System, &folder, &tree, ACTOR, &Receipts(&|_: &Path| false), &[]).unwrap();
    assert!(answer.settled.is_empty());
    let (new, result_tree) = moved(answer.answer, "c", &tip);
    assert_eq!(result_tree, tree);
    assert_eq!(fx.file(&result_tree, "a.txt"), "one\nresolved\nthree\n");
    assert_eq!(fx.file(&result_tree, "later.txt"), "later\n");
    assert_eq!(fx.branch("zone/c"), new);
    assert!(!state.exists());
    let first_new = fx.git.read_ref(&record_ref("c", &first)).unwrap().unwrap();
    let second_new = fx.git.read_ref(&record_ref("c", &second)).unwrap().unwrap();
    assert_eq!(fx.git.read_ref(&record_ref("c", &tip)).unwrap(), Some(new.clone()));
    assert_eq!(fx.git.commit_info(&first_new).unwrap().parents, vec![origin]);
    assert_eq!(fx.git.commit_info(&second_new).unwrap().parents, vec![first_new.clone()]);
    assert_eq!(fx.git.commit_info(&new).unwrap().parents, vec![second_new.clone()]);
    assert_eq!(fx.file(&second_new, "a.txt"), "one\nresolved\nthree\n");
    let after = done_moves(&fx);
    assert_eq!(after.len(), before.len() + 1);
    let op = &after[before.len()];
    assert_eq!(op.len(), 4);
    for entry in [
        RefMove { refname: "refs/heads/zone/c".into(), old: Some(tip.clone()), new: new.clone() },
        RefMove { refname: record_ref("c", &first), old: None, new: first_new },
        RefMove { refname: record_ref("c", &second), old: None, new: second_new },
        RefMove { refname: record_ref("c", &tip), old: None, new },
    ] { assert!(op.contains(&entry), "missing {entry:?} in {op:?}"); }
}

#[test]
fn resolve_two_conflicts_preserves_earlier_resolutions_in_folder_tree() {
    let fx = Fixture::new();
    let base = fx.join_onto("seed", &fx.base, &[("a.txt", "base-a\n"), ("b.txt", "base-b\n")], "shared base");
    fx.set_ref("refs/heads/main", &base);
    fx.set_ref("refs/heads/integration", &base);
    // The remote's main must hold the new base too, or publish refuses it as behind.
    plain(&fx.git.repo, &["push", "origin", "refs/heads/main:refs/heads/main"], &[]);
    fx.join_onto(PUBLISHED, &base, &[("a.txt", "remote-a\n"),("b.txt", "remote-b\n"), ("p.txt", "published\n")], "published");
    let first = fx.join_onto("c", &base, &[("a.txt", "local-a\n"), ("b.txt", "base-b\n")], "first");
    let tip = fx.join_onto("c", &first, &[("a.txt", "local-a\n"), ("b.txt", "local-b\n")], "second");
    let origin = fx.publish();
    let (_, pauses) = after_publish_pausing(&fx.git, &refs(), &zone(PUBLISHED, vec![]), &[zone("c", vec![])], ACTOR, &Receipts(&|_: &Path| false)).unwrap();
    let [pause] = pauses.as_slice() else { panic!("expected one pause: {pauses:?}") };
    let (folder, state) = linked(&fx, pause);
    let before = done_moves(&fx);
    write_markers(&fx, &folder, &fx.git.commit_info(&tip).unwrap().tree, "a.txt");
    std::fs::write(folder.join("a.txt"), "resolved-a\n").unwrap();
    let tree = folder_tree(&folder);
    let answer = resolve_zone_replay(&fx.git, &System, &folder, &tree, ACTOR, &Receipts(&|_: &Path| false), &[]).unwrap();
    let ZoneResolved::Paused(second) = answer.answer else { panic!("expected second pause: {:?}", answer.answer) };
    assert_eq!(second.commit, tip);
    assert_eq!(second.files, vec![PathBuf::from("b.txt")]);
    assert_eq!(second.resolved, vec![PathBuf::from("a.txt")]);
    assert_eq!(fx.branch("zone/c"), tip);
    assert_eq!(done_moves(&fx), before);
    assert!(state.exists());
    write_markers(&fx, &folder, &tree, "b.txt");
    std::fs::write(folder.join("b.txt"), "resolved-b\n").unwrap();
    let tree = folder_tree(&folder);
    let answer = resolve_zone_replay(&fx.git, &System, &folder, &tree, ACTOR, &Receipts(&|_: &Path| false), &[]).unwrap();
    let (new, result_tree) = moved(answer.answer, "c", &tip);
    assert_eq!(result_tree, tree);
    assert_eq!(fx.file(&result_tree, "a.txt"), "resolved-a\n");
    assert_eq!(fx.file(&result_tree, "b.txt"), "resolved-b\n");
    assert_eq!(fx.branch("zone/c"), new);
    assert!(!state.exists());
    let first_new = fx.git.read_ref(&record_ref("c", &first)).unwrap().unwrap();
    assert_eq!(fx.git.commit_info(&first_new).unwrap().parents, vec![origin]);
    assert_eq!(fx.git.commit_info(&new).unwrap().parents, vec![first_new]);
    assert_eq!(fx.git.read_ref(&record_ref("c", &tip)).unwrap(), Some(new));
    assert_eq!(done_moves(&fx).len(), before.len() + 1);
}

#[test]
fn resolve_repeat_after_op_only_removes_saved_state() {
    let fx = Fixture::new();
    fx.join_onto(PUBLISHED, &fx.base, &PUBLISHED_FILES, "published");
    let tip = fx.join_onto("c", &fx.base, &C_FILES, "conflict");
    let origin = fx.publish();
    let (_, pauses) = after_publish_pausing(&fx.git, &refs(), &zone(PUBLISHED, vec![]), &[zone("c", vec![])], ACTOR, &Receipts(&|_: &Path| false)).unwrap();
    let [pause] = pauses.as_slice() else { panic!("expected one pause: {pauses:?}") };
    let (folder, state) = linked(&fx, pause);
    write_markers(&fx, &folder, &fx.git.commit_info(&tip).unwrap().tree, "a.txt");
    std::fs::write(folder.join("a.txt"), "one\nresolved\nthree\n").unwrap();
    let tree = folder_tree(&folder);
    let answer = resolve_zone_replay(&fx.git, &System, &folder, &tree, ACTOR, &Receipts(&|_: &Path| false), &[]).unwrap();
    let (new, result_tree) = moved(answer.answer, "c", &tip);
    assert_eq!(result_tree, tree);
    assert_eq!(fx.git.commit_info(&new).unwrap().parents, vec![origin.clone()]);
    assert_eq!(fx.git.read_ref(&record_ref("c", &tip)).unwrap(), Some(new.clone()));
    assert!(!state.exists());
    let before = done_moves(&fx);
    let text = format!(concat!("{{\"zone\":\"c\",\"tip\":\"{}\",\"origin\":\"{}\",\"commit\":\"{}\",",
        "\"replayed_tip\":\"{}\",\"tree\":\"{}\",\"files\":[\"a.txt\"],\"resolved\":[\"a.txt\"],",
        "\"remaining\":[],\"mapped\":[{{\"source\":\"{}\",\"replayed\":\"{}\"}}],\"deletes\":[],\"writes\":[],",
        "\"files_written\":true,\"new_tip\":\"{}\",\"folder_tree\":\"{}\"}}\n"),
        tip, origin, tip, origin, pause.tree, tip, new, new, tree);
    std::fs::write(&state, text).unwrap();
    let answer = resolve_zone_replay(&fx.git, &System, &folder, &tree, ACTOR, &Receipts(&|_: &Path| false), &[]).unwrap();
    assert!(answer.settled.is_empty());
    assert_eq!(moved(answer.answer, "c", &tip), (new.clone(), tree));
    assert_eq!(fx.branch("zone/c"), new);
    assert_eq!(done_moves(&fx), before);
    assert!(!state.exists());
}

#[test]
fn resolve_refuses_stale_zone_and_keeps_state() {
    let fx = Fixture::new();
    fx.join_onto(PUBLISHED, &fx.base, &PUBLISHED_FILES, "published");
    let tip = fx.join_onto("c", &fx.base, &C_FILES, "conflict");
    let origin = fx.publish();
    let (_, pauses) = after_publish_pausing(&fx.git, &refs(), &zone(PUBLISHED, vec![]), &[zone("c", vec![])], ACTOR, &Receipts(&|_: &Path| false)).unwrap();
    let [pause] = pauses.as_slice() else { panic!("expected one pause: {pauses:?}") };
    let (folder, state) = linked(&fx, pause);
    let text = std::fs::read(&state).unwrap();
    let before = done_moves(&fx);
    fx.set_ref("refs/heads/zone/c", &origin);
    let error = resolve_zone_replay(&fx.git, &System, &folder, &fx.git.commit_info(&tip).unwrap().tree, ACTOR, &Receipts(&|_: &Path| false), &[]).unwrap_err();
    let ZoneResolveError::StateStale { state: actual_state, refname, expected, actual } = error else { panic!("expected stale: {error:?}") };
    assert_eq!((actual_state, refname, expected, actual), (state.clone(), "refs/heads/zone/c".into(), Some(tip), Some(origin.clone())));
    assert_eq!(fx.branch("zone/c"), origin);
    assert_eq!(std::fs::read(&state).unwrap(), text);
    assert_eq!(done_moves(&fx), before);
}

#[test]
fn resolve_publishing_zone_deletes_consumed_record_in_its_move_op() {
    let fx = Fixture::new();
    let a1 = fx.join_onto(PUBLISHED, &fx.base, &PUBLISHED_FILES, "first published");
    let a2 = fx.join_onto(PUBLISHED, &a1, &A2_FILES, "second published");
    let squash = made(&fx, PUBLISHED);
    let chain = replayed_chain(&fx, &a1, &a2);
    let (record1, record2) = (record_ref(PUBLISHED, &a1), record_ref(PUBLISHED, &a2));
    let tip = fx.join_onto(PUBLISHED, &chain.a2_replayed, &[("a.txt", "one\nLOCAL\nthree\n"), ("b.txt", "b\n"), ("p.txt", "published\n"), ("q.txt", "second\n")], "later join");
    let published = land_and_publish(&fx, &squash);
    let origin = commit(&fx.git, &tree(&fx.git, &[("a.txt", "one\nREMOTE\nthree\n"), ("b.txt", "b\n"), ("p.txt", "published\n"), ("q.txt", "second\n")]), std::slice::from_ref(&published), "later origin\n");
    fx.set_ref("refs/heads/main", &origin);
    let (_, pauses) = after_publish_pausing(&fx.git, &refs(), &zone(PUBLISHED, vec![]), &[], ACTOR, &Receipts(&|_: &Path| false)).unwrap();
    let [pause] = pauses.as_slice() else { panic!("expected one pause: {pauses:?}") };
    let (folder, state) = linked(&fx, pause);
    let before = done_moves(&fx);
    assert_eq!(fx.git.read_ref(&record1).unwrap(), Some(chain.a1_replayed.clone()));
    assert_eq!(fx.git.read_ref(&record2).unwrap(), Some(chain.a2_replayed.clone()));
    write_markers(&fx, &folder, &fx.git.commit_info(&tip).unwrap().tree, "a.txt");
    std::fs::write(folder.join("a.txt"), "one\nRESOLVED\nthree\n").unwrap();
    let tree = folder_tree(&folder);
    let answer = resolve_zone_replay(&fx.git, &System, &folder, &tree, ACTOR, &Receipts(&|_: &Path| false), &[]).unwrap();
    let (new, result_tree) = moved(answer.answer, PUBLISHED, &tip);
    assert_eq!(result_tree, tree);
    assert_eq!(fx.git.commit_info(&new).unwrap().parents, vec![origin]);
    assert_eq!(fx.branch("zone/land"), new);
    assert_eq!(fx.git.read_ref(&record1).unwrap(), None);
    assert_eq!(fx.git.read_ref(&record2).unwrap(), None);
    assert_eq!(fx.git.read_ref(&record_ref(PUBLISHED, &tip)).unwrap(), Some(new.clone()));
    assert!(!state.exists());
    let after = done_moves(&fx);
    assert_eq!(after.len(), before.len() + 1);
    let op = &after[before.len()];
    assert_eq!(op.len(), 4);
    for entry in [
        RefMove { refname: "refs/heads/zone/land".into(), old: Some(tip.clone()), new: new.clone() },
        deleted(&record1, &chain.a1_replayed),
        deleted(&record2, &chain.a2_replayed),
        RefMove { refname: record_ref(PUBLISHED, &tip), old: None, new },
    ] { assert!(op.contains(&entry), "missing {entry:?} in {op:?}"); }
}
