// codechi:test zit
use crate::support::{blob, move_branch, op_records, read_file, read_ref, request_target, set_ref, tree_names, write, Fixture};
use snapshot::{save, snapshot_folder};
use std::path::PathBuf;
use wuji_api::{GitFolder, GitObjects, GitRefs, GitRepo};
use wuji_types::{
    ChangeIdError, GitError, OpPhase, OpResult, Oid, OplogError, RefMove, RefusedFile, SaveError, SaveRule,
    SnapshotError, StatusPaths, WujiTrailerError, DEFAULT_SIZE_CAP,
};

fn assert_only_the_snapshot_was_written(f: &Fixture, head: &Oid, index: &Oid, work: &[u8]) {
    assert_eq!(f.git.rev_parse("HEAD").unwrap(), Some(head.clone()));
    assert_eq!(read_ref(f, "refs/heads/main"), Some(head.clone()));
    assert_eq!(f.git.index_tree(&f.top).unwrap(), *index);
    assert_eq!(read_file(f, "root.txt"), Some(work.to_vec()));
    let snapshot = read_ref(f, &f.refname).unwrap();
    assert_eq!(blob(f, &f.git.commit_info(&snapshot).unwrap().tree, "root.txt"), work);
    let records = op_records(f);
    assert_eq!(records.len(), 2);
    assert!(records.iter().all(|record| record.kind == "snapshot"));
}

#[test]
fn save_on_zone_tip_draws_a_new_id_leaves_status_clean_and_next_save_reuses_the_requests_id() {
    let f = Fixture::new(&[]);
    let zone_id = "kkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkk";
    let zone_message = format!("zone tip\n\nWuji-Change-Id: {zone_id}\nWuji-Request: zone-root\nWuji-Zone: snapshot-zone\n");
    let zone_head = move_branch(&f, &f.git.tree_of(&f.head).unwrap(), &zone_message);
    write(&f, "root.txt", b"first saved change\n");
    write(&f, "added.txt", b"new saved file\n");
    let first = save(f.git, &f.log, &*f.files, &f.target, "Save the first change", &[], DEFAULT_SIZE_CAP, &SaveRule::default()).unwrap();
    assert!(first.written);
    assert!(first.refused.is_empty());
    let id = first.change_id.clone().unwrap();
    assert_ne!(id.as_str(), zone_id);
    let info = f.git.commit_info(&first.commit).unwrap();
    assert_eq!(info.parents, vec![zone_head.clone()]);
    assert_eq!(
        info.message,
        format!("Save the first change\n\nWuji-Change-Id: {}\nWuji-Request: request-17\nWuji-Zone: snapshot-zone\n", id.as_str())
    );
    assert_eq!(f.git.rev_parse("HEAD").unwrap(), Some(first.commit.clone()));
    assert_eq!(tree_names(&f, &first.tree), ["added.txt", "root.txt"]);
    assert_eq!(blob(&f, &first.tree, "root.txt"), b"first saved change\n");
    assert_eq!(blob(&f, &first.tree, "added.txt"), b"new saved file\n");
    assert_eq!(f.git.index_tree(&f.top).unwrap(), first.tree);
    assert_eq!(f.git.status_paths(&f.top).unwrap(), StatusPaths::default());
    let records = op_records(&f);
    assert_eq!(records.len(), 4);
    assert_eq!(records[2].kind, "save");
    assert_eq!(records[3].phase, OpPhase::Done);
    assert_eq!(records[3].result, Some(OpResult::Moved));
    assert_eq!(records[3].actor, "snapshot-caller");
    assert_eq!(
        records[3].moves,
        vec![RefMove { refname: "refs/heads/main".into(), old: Some(zone_head), new: first.commit.clone() }]
    );
    write(&f, "root.txt", b"second saved change\n");
    let second = save(f.git, &f.log, &*f.files, &f.target, "Save the second change", &[], DEFAULT_SIZE_CAP, &SaveRule::default()).unwrap();
    assert!(second.written);
    assert_eq!(second.change_id, Some(id.clone()));
    let info = f.git.commit_info(&second.commit).unwrap();
    assert_eq!(info.parents, vec![first.commit]);
    assert_eq!(
        info.message,
        format!("Save the second change\n\nWuji-Change-Id: {}\nWuji-Request: request-17\nWuji-Zone: snapshot-zone\n", id.as_str())
    );
    assert_eq!(blob(&f, &second.tree, "root.txt"), b"second saved change\n");
    assert_eq!(f.git.status_paths(&f.top).unwrap(), StatusPaths::default());
    assert_eq!(op_records(&f).len(), 8);
}

#[test]
fn a_head_of_another_request_or_zone_draws_a_new_change_id() {
    let old_id = "kkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkk";
    for (request, zone) in [("request-17", "other-zone"), ("other-request", "snapshot-zone")] {
        let row = format!("{request}/{zone}");
        let f = Fixture::new(&[]);
        let head_message = format!("theirs\n\nWuji-Change-Id: {old_id}\nWuji-Request: {request}\nWuji-Zone: {zone}\n");
        let head = move_branch(&f, &f.git.tree_of(&f.head).unwrap(), &head_message);
        write(&f, "root.txt", b"saved change\n");
        let saved = save(f.git, &f.log, &*f.files, &f.target, "Save change", &[], DEFAULT_SIZE_CAP, &SaveRule::default()).unwrap();
        assert!(saved.written, "{row}");
        let id = saved.change_id.clone().unwrap();
        assert_ne!(id.as_str(), old_id, "{row}");
        let info = f.git.commit_info(&saved.commit).unwrap();
        assert_eq!(info.parents, vec![head], "{row}");
        assert_eq!(
            info.message,
            format!("Save change\n\nWuji-Change-Id: {}\nWuji-Request: request-17\nWuji-Zone: snapshot-zone\n", id.as_str()),
            "{row}"
        );
    }
}

#[test]
fn unchanged_save_keeps_index_at_heads_tree_and_entries_and_repeat_writes_no_history() {
    let f = Fixture::new(&[]);
    let head_tree = f.git.tree_of(&f.head).unwrap();
    let first = save(f.git, &f.log, &*f.files, &f.target, "Nothing new", &[], DEFAULT_SIZE_CAP, &SaveRule::default()).unwrap();
    assert!(!first.written);
    assert_eq!(first.commit, f.head);
    assert_eq!(first.tree, head_tree);
    assert!(first.change_id.is_none());
    assert!(first.refused.is_empty());
    assert_eq!(f.git.rev_parse("HEAD").unwrap(), Some(f.head.clone()));
    assert_eq!(read_ref(&f, "refs/heads/main"), Some(f.head.clone()));
    assert_eq!(f.git.index_tree(&f.top).unwrap(), head_tree);
    let records = op_records(&f);
    assert_eq!(records.len(), 2);
    assert!(records.iter().all(|record| record.kind == "snapshot"));
    let refs = f.git.list_refs("refs/").unwrap();
    let again = save(f.git, &f.log, &*f.files, &f.target, "Still nothing", &[], DEFAULT_SIZE_CAP, &SaveRule::default()).unwrap();
    assert!(!again.written);
    assert_eq!(again.commit, f.head);
    assert!(again.change_id.is_none());
    assert_eq!(op_records(&f), records);
    assert_eq!(f.git.list_refs("refs/").unwrap(), refs);
    assert_eq!(f.git.rev_parse("HEAD").unwrap(), Some(f.head.clone()));
    assert_eq!(f.git.index_tree(&f.top).unwrap(), head_tree);
    assert_eq!(read_file(&f, "root.txt"), Some(b"base\n".to_vec()));
}

#[test]
fn this_requests_head_without_change_id_refuses_after_snapshot_without_saving_a_branch_commit() {
    let f = Fixture::new(&[]);
    let message = "ours without id\n\nWuji-Request: request-17\nWuji-Zone: snapshot-zone\n";
    let head = move_branch(&f, &f.git.tree_of(&f.head).unwrap(), message);
    write(&f, "root.txt", b"work preserved in snapshot\n");
    let index = f.git.index_tree(&f.top).unwrap();
    match save(f.git, &f.log, &*f.files, &f.target, "Must not invent an id", &[], DEFAULT_SIZE_CAP, &SaveRule::default()).unwrap_err() {
        SaveError::Snapshot(SnapshotError::ChangeIdMissing { head: actual }) => assert_eq!(actual, head),
        other => panic!("expected ChangeIdMissing, got {other:?}"),
    }
    assert_only_the_snapshot_was_written(&f, &head, &index, b"work preserved in snapshot\n");
}

#[test]
fn malformed_change_id_in_head_trailers_is_typed_and_preserves_branch_index_and_work() {
    let f = Fixture::new(&[]);
    let message = "malformed id\n\nWuji-Change-Id: not-an-id\nWuji-Request: request-17\nWuji-Zone: snapshot-zone\n";
    let head = move_branch(&f, &f.git.tree_of(&f.head).unwrap(), message);
    write(&f, "root.txt", b"malformed-head work stays\n");
    let index = f.git.index_tree(&f.top).unwrap();
    match save(f.git, &f.log, &*f.files, &f.target, "Must refuse malformed id", &[], DEFAULT_SIZE_CAP, &SaveRule::default()).unwrap_err() {
        SaveError::Snapshot(SnapshotError::Trailers(WujiTrailerError::ChangeId(ChangeIdError::Malformed { text, .. }))) => {
            assert_eq!(text, "not-an-id");
        }
        other => panic!("expected a malformed change ID, got {other:?}"),
    }
    assert_only_the_snapshot_was_written(&f, &head, &index, b"malformed-head work stays\n");
}

#[test]
fn detached_and_unborn_heads_are_named_before_any_snapshot_commit_ref_or_op_is_written() {
    for detached in [true, false] {
        let f = Fixture::new(&[]);
        let folder = f.top.join("detached");
        let git = if detached {
            f.git.worktree_add(&folder, &f.head, None).unwrap();
            f.git.at(&folder)
        } else {
            set_ref(f.git, "refs/heads/main", Some(&f.head), &Oid::parse(&"0".repeat(40)).unwrap());
            f.git.clone()
        };
        let refs = f.git.list_refs("refs/").unwrap();
        let error = save(&git, &f.log, &*f.files, &f.target, "No branch", &[], DEFAULT_SIZE_CAP, &SaveRule::default()).unwrap_err();
        match (detached, error) {
            (true, SaveError::Snapshot(SnapshotError::DetachedHead { folder: named })) => assert_eq!(named, folder),
            (false, SaveError::Snapshot(SnapshotError::UnbornHead { folder: named })) => assert_eq!(named, f.top),
            (_, other) => panic!("detached={detached}: wrong HEAD refusal: {other:?}"),
        }
        assert_eq!(f.git.list_refs("refs/").unwrap(), refs, "detached={detached}");
        assert!(op_records(&f).is_empty(), "detached={detached}");
        assert_eq!(read_file(&f, "root.txt"), Some(b"base\n".to_vec()), "detached={detached}");
    }
}

#[test]
fn blank_and_multiline_sentences_refuse_before_snapshot_or_any_history_write() {
    let f = Fixture::new(&[]);
    write(&f, "root.txt", b"must not be lost\n");
    let refs = f.git.list_refs("refs/").unwrap();
    let index = f.git.index_tree(&f.top).unwrap();
    for sentence in ["", " \t", "\n", "subject\nbody", "subject\rbody"] {
        let error = save(f.git, &f.log, &*f.files, &f.target, sentence, &[], DEFAULT_SIZE_CAP, &SaveRule::default()).unwrap_err();
        assert!(matches!(error, SaveError::Snapshot(SnapshotError::BadSentence { .. })), "{sentence:?}: {error:?}");
        assert_eq!(f.git.rev_parse("HEAD").unwrap(), Some(f.head.clone()), "{sentence:?}");
        assert_eq!(f.git.list_refs("refs/").unwrap(), refs, "{sentence:?}");
        assert_eq!(f.git.index_tree(&f.top).unwrap(), index, "{sentence:?}");
        assert!(op_records(&f).is_empty(), "{sentence:?}");
        assert_eq!(read_file(&f, "root.txt"), Some(b"must not be lost\n".to_vec()), "{sentence:?}");
    }
}

#[test]
fn a_failed_index_step_produces_index_not_set_after_logged_branch_move_without_touching_files_or_old_index() {
    let f = Fixture::new(&[]);
    write(&f, "root.txt", b"committed but index step blocked\n");
    let index = f.git.index_tree(&f.top).unwrap();
    let failure = GitError::refusal(vec![], "index.lock exists");
    f.git.fail_once("set_index", failure.clone());
    let saved = match save(f.git, &f.log, &*f.files, &f.target, "Save before index failure", &[], DEFAULT_SIZE_CAP, &SaveRule::default()).unwrap_err() {
        SaveError::Snapshot(SnapshotError::IndexNotSet { commit, error }) => {
            assert_eq!(error, failure);
            commit
        }
        other => panic!("expected IndexNotSet, got {other:?}"),
    };
    assert_eq!(f.git.rev_parse("HEAD").unwrap(), Some(saved.clone()));
    let info = f.git.commit_info(&saved).unwrap();
    assert_eq!(info.parents, vec![f.head.clone()]);
    assert_eq!(blob(&f, &info.tree, "root.txt"), b"committed but index step blocked\n");
    assert_eq!(f.git.index_tree(&f.top).unwrap(), index);
    assert_eq!(read_file(&f, "root.txt"), Some(b"committed but index step blocked\n".to_vec()));
    let records = op_records(&f);
    assert_eq!(records.len(), 4);
    assert_eq!(records[3].kind, "save");
    assert_eq!(records[3].phase, OpPhase::Done);
    assert_eq!(records[3].result, Some(OpResult::Moved));
    assert_eq!(records[3].moves[0].new, saved);
}

#[test]
fn a_git_error_is_the_snapshot_git_error_and_leaves_every_later_step_undone() {
    for (method, snapshot_written) in [("head", false), ("commit_with_hooks", true)] {
        let f = Fixture::new(&[]);
        write(&f, "root.txt", b"work\n");
        let failure = GitError::refusal(vec![method.into()], "failed");
        f.git.fail_once(method, failure.clone());
        match save(f.git, &f.log, &*f.files, &f.target, "Save work", &[], DEFAULT_SIZE_CAP, &SaveRule::default()).unwrap_err() {
            SaveError::Snapshot(SnapshotError::Git(error)) => assert_eq!(error, failure, "{method}"),
            other => panic!("{method}: expected Git, got {other:?}"),
        }
        assert_eq!(read_ref(&f, &f.refname).is_some(), snapshot_written, "{method}");
        assert_eq!(read_ref(&f, "refs/heads/main"), Some(f.head.clone()), "{method}");
        assert_eq!(op_records(&f).len(), if snapshot_written { 2 } else { 0 }, "{method}");
        assert_eq!(read_file(&f, "root.txt"), Some(b"work\n".to_vec()), "{method}");
    }
}

#[test]
fn an_oplog_error_at_the_snapshot_or_the_save_move_is_the_snapshot_oplog_error_and_moves_no_branch() {
    for snapshot_taken in [false, true] {
        let row = format!("snapshot_taken={snapshot_taken}");
        let f = Fixture::new(&[]);
        write(&f, "root.txt", b"work\n");
        if snapshot_taken {
            snapshot_folder(f.git, &f.log, &*f.files, &f.target, &[], DEFAULT_SIZE_CAP).unwrap();
        }
        f.log.fail_once("apply", OplogError::UnknownOp { op_id: "missing".into() });
        match save(f.git, &f.log, &*f.files, &f.target, "Save work", &[], DEFAULT_SIZE_CAP, &SaveRule::default()).unwrap_err() {
            SaveError::Snapshot(SnapshotError::Oplog(OplogError::UnknownOp { op_id })) => assert_eq!(op_id, "missing", "{row}"),
            other => panic!("{row}: expected Oplog, got {other:?}"),
        }
        assert_eq!(read_ref(&f, "refs/heads/main"), Some(f.head.clone()), "{row}");
        assert_eq!(f.git.rev_parse("HEAD").unwrap(), Some(f.head.clone()), "{row}");
        assert_eq!(read_ref(&f, &f.refname).is_some(), snapshot_taken, "{row}");
        assert_eq!(op_records(&f).len(), if snapshot_taken { 2 } else { 0 }, "{row}");
    }
}

#[test]
fn a_target_tree_or_publication_error_of_the_snapshot_step_is_forwarded_as_a_snapshot_error() {
    for row in ["target", "tree", "publication"] {
        let f = Fixture::new(&[]);
        write(&f, "root.txt", b"work\n");
        let target = if row == "target" { request_target("snap/shot", None) } else { f.target.clone() };
        match row {
            "target" => {}
            "tree" => f.git.fail_once("snapshot_tree_excluding", GitError::refusal(vec![], "tree failed")),
            _ => f.log.fail_once("apply", OplogError::UnknownOp { op_id: "missing".into() }),
        }
        let result = save(f.git, &f.log, &*f.files, &target, "Save work", &[], DEFAULT_SIZE_CAP, &SaveRule::default());
        match result.unwrap_err() {
            SaveError::Snapshot(SnapshotError::BadTarget { reason }) if row == "target" => {
                assert_eq!(reason, "zone \"snap/shot\" is empty or holds '/'");
            }
            SaveError::Snapshot(SnapshotError::Git(error)) if row == "tree" => assert_eq!(error.stderr, "tree failed"),
            SaveError::Snapshot(SnapshotError::Oplog(OplogError::UnknownOp { op_id })) if row == "publication" => {
                assert_eq!(op_id, "missing");
            }
            other => panic!("{row}: unexpected {other:?}"),
        }
        assert_eq!(read_ref(&f, "refs/heads/main"), Some(f.head.clone()), "{row}");
        assert!(op_records(&f).is_empty(), "{row}");
        assert_eq!(read_file(&f, "root.txt"), Some(b"work\n".to_vec()), "{row}");
    }
}

#[test]
fn an_unchanged_save_applies_the_cap_and_reports_the_refusals() {
    let f = Fixture::new(&[]);
    write(&f, "big.bin", b"12345");
    let saved = save(f.git, &f.log, &*f.files, &f.target, "Nothing but a big file", &[], 4, &SaveRule::default()).unwrap();
    assert!(!saved.written);
    assert_eq!(saved.commit, f.head);
    assert_eq!(saved.refused, vec![RefusedFile { path: PathBuf::from("big.bin"), size: 5, cap: 4 }]);
    assert_eq!(read_file(&f, "big.bin"), Some(b"12345".to_vec()));
}

#[test]
fn a_git_error_from_the_message_tree_or_commit_step_is_the_snapshot_git_error_and_moves_no_branch() {
    for (method, named) in [("with_trailers", None), ("tree_with_paths_answered", Some("root.txt")), ("commit_with_hooks", None)] {
        let f = Fixture::new(&[]);
        write(&f, "root.txt", b"work\n");
        snapshot_folder(f.git, &f.log, &*f.files, &f.target, &[], DEFAULT_SIZE_CAP).unwrap();
        let failure = GitError::refusal(vec![method.into()], "failed");
        f.git.fail_once(method, failure.clone());
        let rule = SaveRule { named: named.into_iter().map(PathBuf::from).collect(), ..SaveRule::default() };
        match save(f.git, &f.log, &*f.files, &f.target, "Save work", &[], DEFAULT_SIZE_CAP, &rule).unwrap_err() {
            SaveError::Snapshot(SnapshotError::Git(error)) => assert_eq!(error, failure, "{method}"),
            other => panic!("{method}: expected Git, got {other:?}"),
        }
        assert_eq!(read_ref(&f, "refs/heads/main"), Some(f.head.clone()), "{method}");
        assert_eq!(op_records(&f).len(), 2, "{method}");
        assert_eq!(read_file(&f, "root.txt"), Some(b"work\n".to_vec()), "{method}");
    }
}
