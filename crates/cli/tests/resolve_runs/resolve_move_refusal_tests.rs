// codechi:test rit
use crate::{objects::assert_one_rebase, paused::Paused, support::*};
use std::fs;
use wuji_api::{GitObjects, GitRefs};

#[test]
fn resolve_move_refusal_names_zone_changed_path_and_snapshot_that_keeps_local_work() {
    let r = Paused::new(true); r.first(); let f = &r.f;
    f.write("src/file", b"chosen resolution\n"); f.write("sub/keep", b"local obstruction must survive\n");
    let state_before = fs::read_to_string(&r.state).unwrap();
    let state_before = state_before.strip_suffix('\n').expect("state file's trailing newline").to_string();
    let literal = f.commit(&r.old, &[("src/file", b"chosen resolution\n")], "literal resolution\n");
    let blob = |oid: &wuji_types::Oid| String::from_utf8(raw(&f.git, &["rev-parse", &format!("{oid}:src/file")])).unwrap().trim().to_string();
    let key = format!("{}-{}-{}", blob(&f.base), blob(&r.zone), blob(&r.old));
    let report = f.report(&["--json", "resolve"], "resolve", 3, "refused"); let new = f.head();
    assert_eq!(raw(&f.local(), &["write-tree"]), format!("{}\n", f.git.commit_info(&r.old).unwrap().tree).as_bytes());
    assert_eq!(fs::read(f.request.join("sub/keep")).unwrap(), b"local obstruction must survive\n");
    assert_eq!(fs::read(f.request.join("src/file")).unwrap(), b"chosen resolution\n");
    assert_ne!(new, r.old); assert_eq!(report.text("owner"), "this request's folder");
    let snap = f.git.read_ref(SNAP).unwrap().unwrap();
    // The snapshot before resolve wrote the local edits, so the refused move names that move first; then the rebase
    // done, the paths in the way and the snapshot that keeps them.
    assert_eq!(report.strings("lines"), &[
        "the snapshot ref moved as the work was saved first".to_string(),
        format!("rebased: {REQUEST} moved from {} to {new}", r.old),
        "the folder could not move; edits on paths the zone changed stand in the way:".to_string(),
        "  sub/keep".to_string(),
        format!("they are kept in {SNAP} at {snap}"),
    ]);
    assert_eq!(report.text("next"), "put those files back to the folder's version, then ccwuji join");
    assert_eq!(f.blob(&snap, "sub/keep"), b"local obstruction must survive\n");
    assert_eq!(f.blob(&snap, "src/file"), b"chosen resolution\n");
    assert_eq!(f.blob(&new, "sub/keep"), b"zone changed this path\n");
    assert_eq!(f.blob(&new, "src/file"), b"chosen resolution\n");
    assert_eq!(f.git.read_ref(ZONE).unwrap(), Some(r.zone.clone())); assert_one_rebase(f, &r.old, &new);
    assert!(!r.state.exists()); assert!(!f.lock_path().exists());
    // Binary status and Oplog's valued log: the durable tree is old tip + resolved paths, not the new tip.
    let expected_tree = crate::objects::tree(f, &r.old, &[("src/file", b"chosen resolution\n")], &[], &[]);
    assert_ne!(expected_tree, f.git.commit_info(&new).unwrap().tree);
    let before_read = f.observe();
    let pending = f.status();
    assert_eq!(pending.text("stalled_from"), r.old.as_str()); assert_eq!(pending.text("stalled_to"), new.as_str());
    assert_eq!(f.last_move().values[0], ("folder_tree".into(), expected_tree.to_string()));
    assert_eq!(f.observe(), before_read, "reading the valued log must not write or move anything");
    let files = oplog_files::Files::at(&f.common);
    let valued = oplog::read_valued_log_in(files.store()).unwrap();
    let folder_value = ("folder_tree".to_string(), expected_tree.as_str().to_string());
    // Pin the bases and the one conflicting path's remembered resolution on intent and done.
    let base = |oid: &wuji_types::Oid| format!("{{\"base\":\"{oid}\",\"partners\":[]}}");
    let expected = vec![folder_value, ("join_state".to_string(), state_before),
        ("base_before".to_string(), base(&f.base)), ("base_after".to_string(), base(&r.zone)),
        (format!("resolution {key}"), format!("none {}", blob(&literal)))];
    for record in valued.records.iter().filter(|v| v.record.kind == "join-rebase") {
        assert_eq!(record.values, expected);
    }

    // Follow the refusal's actual next step, leaving the chosen resolution intact.
    raw(&f.local(), &["checkout", "--", "sub/keep"]);
    assert_eq!(fs::read(f.request.join("sub/keep")).unwrap(), b"keep\n");
    let start = f.records().len();
    let done = f.report(&["--json", "join"], "join", 0, "joined");
    assert_eq!(done.text("finished_move_from"), r.old.as_str());
    assert_eq!(done.text("finished_move_to"), new.as_str());
    assert!(!done.flag("saved_written"), "catch-up precedes save; old folder bytes are not new request work");
    // After catch-up, join fast-forwards the zone to the already-rebased request (run_join).
    assert_eq!(f.head(), new); assert_eq!(f.git.read_ref(ZONE).unwrap(), Some(new.clone()));
    assert_eq!(fs::read(f.request.join("src/file")).unwrap(), b"chosen resolution\n");
    assert_eq!(fs::read(f.request.join("sub/keep")).unwrap(), b"zone changed this path\n");
    assert_eq!(fs::read(f.request.join("src/upstream")).unwrap(), b"advanced zone work\n");
    assert_eq!(raw(&f.local(), &["write-tree"]), format!("{}\n", f.git.commit_info(&new).unwrap().tree).as_bytes());
    assert!(raw(&f.local(), &["status", "--porcelain"]).is_empty());
    let records = f.records();
    let first_snapshot = records[start..].iter().find(|r| r.kind == "snapshot" && r.phase == wuji_types::OpPhase::Done).unwrap();
    assert_eq!(f.blob(&first_snapshot.moves[0].new, "sub/keep"), b"keep\n");
    assert_eq!(f.blob(&first_snapshot.moves[0].new, "src/file"), b"chosen resolution\n");
    assert_eq!(f.blob(&snap, "sub/keep"), b"local obstruction must survive\n");
    assert_one_rebase(f, &r.old, &new); assert!(!r.state.exists()); assert!(!f.lock_path().exists());
    let before_repeat = f.observe();
    let repeat = f.report(&["--json", "join"], "join", 0, "joined");
    assert_eq!(repeat.text("finished_move_to"), new.as_str()); assert!(!repeat.flag("saved_written"));
    assert_eq!(f.observe(), before_repeat); assert!(!f.lock_path().exists());
}
