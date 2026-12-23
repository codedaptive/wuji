// codechi:test rit
use crate::support::{move_branch, op_records, read_file, read_ref, set_ref, tree_of, write, Fixture};
use snapshot::{
    save_from_snapshot, snapshot_folder, RefusedPath, SaveError, SaveRule, SavedChange, SavedPath, SnapshotError,
    DEFAULT_SIZE_CAP,
};
use std::path::PathBuf;
use wuji_api::{GitFolder, GitObjects, GitRefs, GitRepo};
use wuji_types::{
    ChangeIdError, GitError, OpPhase, OpResult, Oid, OplogError, RefMove, StatusPaths, WujiTrailerError,
};

#[test]
fn an_unchanged_snapshot_leaves_the_branch_at_built_on_and_sets_the_index_to_its_tree() {
    let f = Fixture::new(&[]);
    let snap = snapshot_folder(f.git, &f.log, &*f.files, &f.target, &[], DEFAULT_SIZE_CAP).unwrap();
    let snap_commit = snap.commit.clone();
    write(&f, "later.txt", b"added after snapshot\n");
    let saved = save_from_snapshot(f.git, &f.log, &f.target, "Save unchanged work", &f.head, snap, &SaveRule::default()).unwrap();
    assert!(!saved.outcome.written);
    assert_eq!(saved.outcome.commit, f.head);
    assert!(saved.outcome.change_id.is_none());
    assert!(saved.outcome.saved.is_empty());
    assert_eq!(f.git.rev_parse("HEAD").unwrap(), Some(f.head.clone()));
    assert_eq!(read_ref(&f, "refs/heads/main"), Some(f.head.clone()));
    assert_eq!(read_ref(&f, &f.refname), Some(snap_commit));
    assert_eq!(f.git.index_tree(&f.top).unwrap(), f.git.tree_of(&f.head).unwrap());
    assert_eq!(
        f.git.status_paths(&f.top).unwrap(),
        StatusPaths { untracked: vec![PathBuf::from("later.txt")], ..StatusPaths::default() }
    );
}

#[test]
fn a_moved_branch_refuses_a_changed_snapshot_and_keeps_the_foreign_commit_and_files() {
    let f = Fixture::new(&[]);
    write(&f, "root.txt", b"our captured work\n");
    let snap = snapshot_folder(f.git, &f.log, &*f.files, &f.target, &[], DEFAULT_SIZE_CAP).unwrap();
    write(&f, "foreign.txt", b"foreign work\n");
    let foreign_tree = tree_of(&f, &[("root.txt", b"base\n"), ("foreign.txt", b"foreign work\n")]);
    let foreign = move_branch(&f, &foreign_tree, "Foreign commit");
    let index_before = f.git.index_tree(&f.top).unwrap();
    match save_from_snapshot(f.git, &f.log, &f.target, "Save captured work", &f.head, snap, &SaveRule::default()).unwrap_err() {
        SaveError::Snapshot(SnapshotError::BranchMoved(record)) => {
            assert_eq!(record.phase, OpPhase::Failed);
            assert_eq!(record.result, Some(OpResult::Stale { refname: "refs/heads/main".into(), actual: Some(foreign.clone()) }));
        }
        other => panic!("expected BranchMoved, got {other:?}"),
    }
    assert_eq!(f.git.rev_parse("HEAD").unwrap(), Some(foreign.clone()));
    assert_eq!(read_ref(&f, "refs/heads/main"), Some(foreign));
    assert_eq!(f.git.index_tree(&f.top).unwrap(), index_before);
    assert_eq!(read_file(&f, "root.txt"), Some(b"our captured work\n".to_vec()));
    assert_eq!(read_file(&f, "foreign.txt"), Some(b"foreign work\n".to_vec()));
    assert_eq!(op_records(&f).len(), 4);
}

#[test]
fn a_moved_branch_refuses_an_unchanged_snapshot_without_resetting_the_index() {
    let f = Fixture::new(&[]);
    let snap = snapshot_folder(f.git, &f.log, &*f.files, &f.target, &[], DEFAULT_SIZE_CAP).unwrap();
    let staged = tree_of(&f, &[("root.txt", b"base\n"), ("foreign.txt", b"staged foreign tree\n")]);
    f.git.set_index(&f.top, &staged).unwrap();
    let foreign = move_branch(&f, &staged, "Foreign commit");
    let error = save_from_snapshot(f.git, &f.log, &f.target, "Save unchanged work", &f.head, snap, &SaveRule::default()).unwrap_err();
    assert!(matches!(error, SaveError::Snapshot(SnapshotError::BranchMoved(_))), "{error:?}");
    assert_eq!(f.git.rev_parse("HEAD").unwrap(), Some(foreign));
    assert_eq!(f.git.index_tree(&f.top).unwrap(), staged);
    assert_eq!(read_file(&f, "root.txt"), Some(b"base\n".to_vec()));
    assert_eq!(read_file(&f, "foreign.txt"), None);
}

#[test]
fn a_blank_or_multiline_sentence_is_bad_sentence_before_any_write() {
    for sentence in ["", " \t", "\n", "subject\nbody", "subject\rbody"] {
        let f = Fixture::new(&[]);
        write(&f, "root.txt", b"captured\n");
        let snap = snapshot_folder(f.git, &f.log, &*f.files, &f.target, &[], DEFAULT_SIZE_CAP).unwrap();
        let refs = f.git.list_refs("refs/").unwrap();
        let records = op_records(&f);
        let error = save_from_snapshot(f.git, &f.log, &f.target, sentence, &f.head, snap, &SaveRule::default()).unwrap_err();
        assert!(matches!(error, SaveError::Snapshot(SnapshotError::BadSentence { .. })), "{sentence:?}: {error:?}");
        assert_eq!(f.git.list_refs("refs/").unwrap(), refs, "{sentence:?}");
        assert_eq!(op_records(&f), records, "{sentence:?}");
    }
}

#[test]
fn a_detached_or_unborn_head_is_named_before_any_write() {
    for detached in [true, false] {
        let f = Fixture::new(&[]);
        write(&f, "root.txt", b"captured\n");
        let snap = snapshot_folder(f.git, &f.log, &*f.files, &f.target, &[], DEFAULT_SIZE_CAP).unwrap();
        let folder = f.top.join("detached");
        let git = if detached {
            f.git.worktree_add(&folder, &f.head, None).unwrap();
            f.git.at(&folder)
        } else {
            set_ref(f.git, "refs/heads/main", Some(&f.head), &Oid::parse(&"0".repeat(40)).unwrap());
            f.git.clone()
        };
        let refs = f.git.list_refs("refs/").unwrap();
        let records = op_records(&f);
        let error = save_from_snapshot(&git, &f.log, &f.target, "No branch", &f.head, snap, &SaveRule::default()).unwrap_err();
        match (detached, error) {
            (true, SaveError::Snapshot(SnapshotError::DetachedHead { folder: named })) => assert_eq!(named, folder),
            (false, SaveError::Snapshot(SnapshotError::UnbornHead { folder: named })) => assert_eq!(named, f.top),
            (_, other) => panic!("detached={detached}: wrong HEAD refusal: {other:?}"),
        }
        assert_eq!(f.git.list_refs("refs/").unwrap(), refs, "detached={detached}");
        assert_eq!(op_records(&f), records, "detached={detached}");
    }
}

#[test]
fn the_change_id_comes_from_built_on_and_not_from_the_moved_head() {
    for (row, id_line) in [("missing", ""), ("malformed", "Wuji-Change-Id: not-an-id\n")] {
        let f = Fixture::new(&[]);
        let tree = f.git.tree_of(&f.head).unwrap();
        let message = format!("built on\n\n{id_line}Wuji-Request: request-17\nWuji-Zone: snapshot-zone\n");
        let built_on = move_branch(&f, &tree, &message);
        write(&f, "root.txt", b"captured\n");
        let snap = snapshot_folder(f.git, &f.log, &*f.files, &f.target, &[], DEFAULT_SIZE_CAP).unwrap();
        let moved_message = "moved\n\nWuji-Change-Id: kkkkllllmmmmnnnnooooppppqqqqrrrr\nWuji-Request: request-17\nWuji-Zone: snapshot-zone\n";
        let moved = move_branch(&f, &tree, moved_message);
        let error = save_from_snapshot(f.git, &f.log, &f.target, "Save captured", &built_on, snap, &SaveRule::default()).unwrap_err();
        match (row, error) {
            ("missing", SaveError::Snapshot(SnapshotError::ChangeIdMissing { head })) => assert_eq!(head, built_on),
            (
                "malformed",
                SaveError::Snapshot(SnapshotError::Trailers(WujiTrailerError::ChangeId(ChangeIdError::Malformed { text, .. }))),
            ) => assert_eq!(text, "not-an-id"),
            (_, other) => panic!("{row}: unexpected {other:?}"),
        }
        assert_eq!(f.git.rev_parse("HEAD").unwrap(), Some(moved), "{row}");
    }
}

#[test]
fn captured_paths_meet_the_refuse_patterns_unless_named_exactly() {
    for (row, named) in [("unnamed", None), ("named exactly", Some(".env"))] {
        let f = Fixture::new(&[]);
        write(&f, ".env", b"secret\n");
        write(&f, "clean", b"clean\n");
        let snap = snapshot_folder(f.git, &f.log, &*f.files, &f.target, &[], DEFAULT_SIZE_CAP).unwrap();
        let rule = SaveRule {
            named: named.into_iter().map(PathBuf::from).collect(),
            refuse: vec!["**/.env".into()],
            ..SaveRule::default()
        };
        let result = save_from_snapshot(f.git, &f.log, &f.target, "Save captured", &f.head, snap, &rule);
        match (named, result) {
            (None, Err(SaveError::PathsRefused { paths })) => assert_eq!(paths, vec![
                RefusedPath { path: ".env".into(), why: "matches **/.env".into() },
            ]),
            (Some(_), Ok(saved)) => assert_eq!(saved.outcome.saved, vec![
                SavedPath { path: ".env".into(), change: SavedChange::Added },
            ]),
            (_, other) => panic!("{row}: unexpected {other:?}"),
        }
    }
}

#[test]
fn a_refused_captured_path_keeps_the_index_snapshot_and_log_and_makes_no_commit() {
    let f = Fixture::new(&[]);
    write(&f, "outside", b"captured\n");
    let snap = snapshot_folder(f.git, &f.log, &*f.files, &f.target, &[], DEFAULT_SIZE_CAP).unwrap();
    let snap_commit = snap.commit.clone();
    let index = f.git.index_tree(&f.top).unwrap();
    let records = op_records(&f);
    let failure = GitError::refusal(vec![], "commit must not be attempted");
    f.git.fail_once("commit_with_hooks", failure.clone());
    let rule = SaveRule { allowed: vec!["src".into()], ..SaveRule::default() };
    match save_from_snapshot(f.git, &f.log, &f.target, "Save captured", &f.head, snap, &rule).unwrap_err() {
        SaveError::PathsRefused { paths } => assert_eq!(paths, vec![
            RefusedPath { path: "outside".into(), why: "outside the request's paths".into() },
        ]),
        other => panic!("expected PathsRefused, got {other:?}"),
    }
    assert_eq!(f.git.index_tree(&f.top).unwrap(), index);
    assert_eq!(read_ref(&f, &f.refname), Some(snap_commit));
    assert_eq!(op_records(&f), records);
    assert_eq!(f.git.rev_parse("HEAD").unwrap(), Some(f.head.clone()));
    let tree = f.git.tree_of(&f.head).unwrap();
    assert_eq!(f.git.commit_with_hooks(&tree, &[f.head.clone()], "probe", None, None).err(), Some(failure));
}

#[test]
fn an_unchanged_capture_repairs_a_stale_index_and_writes_no_save_op() {
    let f = Fixture::new(&[]);
    let snap = snapshot_folder(f.git, &f.log, &*f.files, &f.target, &[], DEFAULT_SIZE_CAP).unwrap();
    let stale = tree_of(&f, &[("root.txt", b"base\n"), ("stale.txt", b"staged\n")]);
    f.git.set_index(&f.top, &stale).unwrap();
    let records = op_records(&f);
    let saved = save_from_snapshot(f.git, &f.log, &f.target, "Save unchanged work", &f.head, snap, &SaveRule::default()).unwrap();
    assert!(!saved.outcome.written);
    assert_eq!(f.git.index_tree(&f.top).unwrap(), f.git.tree_of(&f.head).unwrap());
    assert_eq!(op_records(&f), records);
    assert_eq!(read_ref(&f, "refs/heads/main"), Some(f.head.clone()));
}

#[test]
fn a_written_save_from_snapshot_logs_only_the_branch_move() {
    let f = Fixture::new(&[]);
    write(&f, "root.txt", b"captured\n");
    let snap = snapshot_folder(f.git, &f.log, &*f.files, &f.target, &[], DEFAULT_SIZE_CAP).unwrap();
    let records_before = op_records(&f);
    let saved = save_from_snapshot(f.git, &f.log, &f.target, "Save captured", &f.head, snap, &SaveRule::default()).unwrap().outcome;
    let records = op_records(&f);
    assert_eq!(records.len(), 4);
    assert_eq!(records[..2], records_before[..]);
    for record in &records[2..] {
        assert_eq!(record.kind, "save");
        assert_eq!(record.moves, vec![RefMove {
            refname: "refs/heads/main".into(),
            old: Some(f.head.clone()),
            new: saved.commit.clone(),
        }]);
    }
    assert_eq!(records[3].phase, OpPhase::Done);
    assert_eq!(records[3].result, Some(OpResult::Moved));
}

#[test]
fn a_failed_read_of_built_on_or_write_of_the_commit_is_the_git_error() {
    for method in ["commit_info", "commit_with_hooks"] {
        let f = Fixture::new(&[]);
        write(&f, "root.txt", b"captured\n");
        let snap = snapshot_folder(f.git, &f.log, &*f.files, &f.target, &[], DEFAULT_SIZE_CAP).unwrap();
        let failure = GitError::refusal(vec![method.into()], "failed");
        f.git.fail_once(method, failure.clone());
        match save_from_snapshot(f.git, &f.log, &f.target, "Save captured", &f.head, snap, &SaveRule::default()).unwrap_err() {
            SaveError::Snapshot(SnapshotError::Git(error)) => assert_eq!(error, failure, "{method}"),
            other => panic!("{method}: expected Git, got {other:?}"),
        }
        assert_eq!(read_ref(&f, "refs/heads/main"), Some(f.head.clone()), "{method}");
        assert_eq!(op_records(&f).len(), 2, "{method}");
    }
}

#[test]
fn a_failed_save_apply_is_the_oplog_error_and_moves_no_branch() {
    let f = Fixture::new(&[]);
    write(&f, "root.txt", b"captured\n");
    let snap = snapshot_folder(f.git, &f.log, &*f.files, &f.target, &[], DEFAULT_SIZE_CAP).unwrap();
    f.log.fail_once("apply", OplogError::UnknownOp { op_id: "missing".into() });
    match save_from_snapshot(f.git, &f.log, &f.target, "Save captured", &f.head, snap, &SaveRule::default()).unwrap_err() {
        SaveError::Snapshot(SnapshotError::Oplog(OplogError::UnknownOp { op_id })) => assert_eq!(op_id, "missing"),
        other => panic!("expected Oplog, got {other:?}"),
    }
    assert_eq!(read_ref(&f, "refs/heads/main"), Some(f.head.clone()));
    assert_eq!(op_records(&f).len(), 2);
}

#[test]
fn a_failed_index_update_is_index_not_set_naming_the_written_commit() {
    let f = Fixture::new(&[]);
    write(&f, "root.txt", b"captured\n");
    let snap = snapshot_folder(f.git, &f.log, &*f.files, &f.target, &[], DEFAULT_SIZE_CAP).unwrap();
    let failure = GitError::refusal(vec![], "index.lock exists");
    f.git.fail_once("set_index", failure.clone());
    match save_from_snapshot(f.git, &f.log, &f.target, "Save captured", &f.head, snap, &SaveRule::default()).unwrap_err() {
        SaveError::Snapshot(SnapshotError::IndexNotSet { commit, error }) => {
            assert_eq!(error, failure);
            assert_ne!(commit, f.head);
            assert_eq!(read_ref(&f, "refs/heads/main"), Some(commit));
        }
        other => panic!("expected IndexNotSet, got {other:?}"),
    }
}
