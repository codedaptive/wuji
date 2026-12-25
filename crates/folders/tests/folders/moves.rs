// codechi:test zit
use super::move_support::{assert_move_op, assert_step_refused, caller_move, MoveFixture, ACTOR, BRANCH};
use crate::support::{commit_paths, folder_log, set_ref, write};
use crate::NO_WAIT;
use folders::move_folder_with_receipts;
use folders::record::record_path;
use wuji_types::{
    FolderError, FolderMoveOutcome, GitError, HeldLockError, LockName, LockRecord, Op, OpPhase, OpResult, RefMove,
};
use std::path::PathBuf;
use wuji_api::{FileSystem, GitFolder, GitObjects, GitRefs};

#[test]
fn branch_already_at_new_moves_its_files_while_the_oplog_is_held() {
    let m = MoveFixture::new();
    set_ref(m.f.git, BRANCH, Some(&m.f.head), &m.new);
    let log = m.log();
    m.f.log.hold_lock(&LockName::Oplog, LockRecord {
        start: None, pid: 42, host: "other-host".into(), key: "other-op".into(), since: 100,
    });
    move_folder_with_receipts(
        m.f.git, folder_log!(m.f), &m.folder, &m.f.head, &m.new, true, ACTOR, None, &|_| false, NO_WAIT,
    ).unwrap();
    m.assert_moved();
    assert_eq!(m.log(), log);
}

#[test]
fn a_branch_put_back_at_old_moves_again_under_a_new_operation() {
    let m = MoveFixture::new();
    m.move_saved(true).unwrap();
    let first = m.log();
    set_ref(m.f.git, BRANCH, Some(&m.new), &m.f.head);
    let back = m.f.git.folder_move_with_receipts(&m.folder, &m.new, &m.f.head, &|_| false).unwrap();
    assert_eq!(back, FolderMoveOutcome::Moved);
    m.move_saved(true).unwrap();
    m.assert_moved();
    let added = m.log()[first.len()..].to_vec();
    assert_eq!(added.iter().map(|r| r.phase).collect::<Vec<_>>(), [OpPhase::Intent, OpPhase::Done]);
    assert_ne!(added[1].op_id, first.last().unwrap().op_id);
}

#[test]
fn a_branch_moved_during_the_files_move_is_refused_naming_where_it_now_is() {
    let m = MoveFixture::new();
    let other = commit_paths(m.f.git, &m.f.head, &[("kit/zone/other", Some(b"other\n"))], "someone else's commit");
    m.f.git.move_ref_before("folder_move_with_receipts", 0, BRANCH, Some(other.clone()));
    match m.move_saved(true) {
        Err(HeldLockError::Work(FolderError::BranchElsewhere { branch, at, old, new })) => {
            assert_eq!(branch, BRANCH);
            assert_eq!(at, Some(other.clone()));
            assert_eq!((old, new), (m.f.head.clone(), m.new.clone()));
        }
        result => panic!("expected BranchElsewhere: {result:?}"),
    }
    assert_eq!(m.f.git.read_ref(BRANCH).unwrap(), Some(other));
}

#[test]
fn a_git_failure_in_the_move_is_returned_as_git_with_nothing_moved() {
    for method in ["head", "folder_move_with_receipts", "set_index"] {
        let m = MoveFixture::new();
        write(&m.f, &m.folder, "kit/zone/file", b"in the way of the plain move\n");
        let tree = m.f.git.tree_of(&m.f.head).unwrap();
        let before = m.observe();
        let failure = GitError::refusal(vec![], format!("{method} failed"));
        m.f.git.fail_once(method, failure.clone());
        match caller_move(&m.f, &m.folder, &m.f.head, &m.new, true, Some(&tree)) {
            Err(HeldLockError::Work(FolderError::Git(error))) => assert_eq!(error, failure),
            result => panic!("{method}: expected Git: {result:?}"),
        }
        let mut after = m.observe();
        if method == "head" {
            assert_eq!(after.log, before.log, "{method}");
        } else {
            let added = &after.log[before.log.len()..];
            assert_eq!(added.len(), 2, "{method}");
            assert_eq!(added[0].phase, OpPhase::Intent, "{method}");
            assert_eq!(added[1].phase, OpPhase::Failed, "{method}");
            assert!(matches!(added[1].result, Some(OpResult::StepRefused { .. })), "{method}");
            assert_eq!(added[0].op_id, added[1].op_id, "{method}");
        }
        after.log = before.log.clone();
        assert_eq!(after, before, "{method}");
    }
}

fn stage(m: &MoveFixture, path: &str, bytes: &[u8]) {
    let git = m.f.git;
    let patch = git.tree_of_files(&[(path.to_string(), git.write_blob(bytes).unwrap())]).unwrap();
    let index = m.local.index_tree(&m.folder).unwrap();
    let staged = git.tree_with_paths_answered(&index, &patch, &[PathBuf::from(path)]).unwrap();
    m.local.set_index(&m.folder, &staged).unwrap();
}

#[test]
fn unsaved_folder_is_refused_with_save_next_step_and_no_ref_index_file_or_log_change() {
    let m = MoveFixture::new();
    write(&m.f, &m.folder, "kit/zone/file", b"actual unsaved local work\n");
    let before = m.observe();
    let error = m.move_saved(false).unwrap_err();
    let HeldLockError::Work(error) = error else { panic!("expected work refusal: {error:?}") };
    let text = error.to_string();
    assert!(text.contains("ccwuji save"), "{text}");
    assert!(matches!(error, FolderError::NotSaved { path } if path == m.folder));
    assert_eq!(m.observe(), before);
}

#[test]
fn branch_already_at_new_gets_its_stale_files_and_index_moved_without_another_operation() {
    let m = MoveFixture::new();
    set_ref(m.f.git, BRANCH, Some(&m.f.head), &m.new);
    assert_eq!(m.local.index_tree(&m.folder).unwrap(), m.f.git.tree_of(&m.f.head).unwrap());
    assert_eq!(m.f.files.read(&m.folder.join("kit/zone/file")).unwrap().unwrap(), b"zone\n");
    let refs = m.refs();
    let log = m.log();
    let record = m.f.files.read(&record_path(&m.git_dir)).unwrap();
    m.move_saved(true).unwrap();
    m.assert_moved();
    assert_eq!(m.refs(), refs);
    assert_eq!(m.log(), log);
    assert_eq!(m.f.files.read(&record_path(&m.git_dir)).unwrap(), record);
    m.move_saved(true).unwrap();
    m.assert_moved();
    assert_eq!(m.refs(), refs);
    assert_eq!(m.log(), log);
}

#[test]
fn branch_at_old_moves_only_the_request_branch_with_one_exact_folder_move_operation_and_repeat_is_inert() {
    let m = MoveFixture::new();
    let start = m.log().len();
    let mut expected_refs = m.refs();
    expected_refs.insert(BRANCH.into(), m.new.clone());
    let record = m.f.files.read(&record_path(&m.git_dir)).unwrap();
    m.move_saved(true).unwrap();
    m.assert_moved();
    assert_eq!(m.refs(), expected_refs);
    assert_eq!(m.f.files.read(&record_path(&m.git_dir)).unwrap(), record);
    assert_move_op(&m.log()[start..], &m.f.head, &m.new);
    let after = m.observe();
    m.move_saved(true).unwrap();
    m.assert_moved();
    assert_eq!(m.observe(), after);
}

#[test]
fn local_obstructions_refuse_with_a_failed_step_op_and_leave_folder_and_branch_unchanged() {
    for obstruction in ["unstaged", "staged", "untracked"] {
        let m = MoveFixture::new();
        let untracked = obstruction == "untracked";
        let blocked = if untracked { "kit/zone/new" } else { "kit/zone/file" };
        write(&m.f, &m.folder, blocked, b"must not be overwritten\n");
        if obstruction == "staged" { stage(&m, blocked, b"must not be overwritten\n"); }
        let status = m.local.status_paths(&m.folder).unwrap();
        let (listed, other) = if untracked { (status.untracked, status.changed) } else { (status.changed, status.untracked) };
        assert_eq!(listed, [PathBuf::from(blocked)], "{obstruction} fixture precondition");
        assert!(other.is_empty(), "{obstruction} fixture precondition");
        let before = m.observe();
        let start = m.log().len();
        let error = m.move_saved(true).expect_err(&format!("{obstruction} obstruction must refuse without overwriting {blocked}"));
        match error {
            HeldLockError::Work(FolderError::MoveRefused { path, paths }) => {
                assert_eq!(path, m.folder);
                assert_eq!(paths, vec![PathBuf::from(blocked)], "{obstruction}");
            }
            other => panic!("expected MoveRefused for {obstruction}: {other:?}"),
        }
        let mut after = m.observe();
        after.log = before.log.clone();
        assert_eq!(after, before, "{obstruction}");
        assert_step_refused(&m.log()[start..], &m.f.head, &m.new,
            &format!("{} was not moved: local changes are in the way at {}; nothing changed", m.folder.display(), blocked));
        assert_eq!(m.f.git.read_ref(BRANCH).unwrap(), Some(m.f.head.clone()));
    }
}

#[test]
fn ignored_obstruction_is_replaced_by_the_target_blob_while_unrelated_ignored_work_survives() {
    let m = MoveFixture::new();
    m.f.git.mark_ignored(&m.folder, "kit/zone/new").unwrap();
    m.f.git.mark_ignored(&m.folder, "local-ignored").unwrap();
    write(&m.f, &m.folder, "kit/zone/new", b"ignored bytes may be replaced\n");
    write(&m.f, &m.folder, "local-ignored", b"unrelated ignored bytes stay\n");
    let status = m.local.status_paths(&m.folder).unwrap();
    assert!(status.changed.is_empty(), "{:?}", status.changed);
    assert!(status.untracked.is_empty(), "{:?}", status.untracked);
    let start = m.log().len();
    m.move_saved(true).unwrap();
    m.assert_moved();
    let status = m.local.status_paths(&m.folder).unwrap();
    assert!(status.changed.is_empty(), "{:?}", status.changed);
    assert!(status.untracked.is_empty(), "{:?}", status.untracked);
    assert_eq!(m.f.files.read(&m.folder.join("kit/zone/new")).unwrap().unwrap(), b"new path bytes\n");
    assert_eq!(m.f.files.read(&m.folder.join("local-ignored")).unwrap().unwrap(), b"unrelated ignored bytes stay\n");
    assert_move_op(&m.log()[start..], &m.f.head, &m.new);
    let after = m.observe();
    m.move_saved(true).unwrap();
    assert_eq!(m.observe(), after);
}

#[test]
fn killed_inside_folder_move_step_recovers_open_intent_and_repeats_to_new() {
    let m = MoveFixture::new();
    let start = m.log().len();
    let mut expected_refs = m.refs();
    expected_refs.insert(BRANCH.into(), m.new.clone());
    let killed = Op {
        op_id: "killed-move".into(),
        key: format!("folders:move:{BRANCH}@{}..{}", m.f.head, m.new),
        kind: "folder-move".into(),
        actor: ACTOR.into(),
        reason: format!("move folder branch {BRANCH} to {}", m.new),
        at: 0,
        moves: vec![RefMove { refname: BRANCH.into(), old: Some(m.f.head.clone()), new: m.new.clone() }],
    };
    m.f.log.set_open_intent(&killed, &[]);
    let moved = m.f.git.folder_move_with_receipts(&m.folder, &m.f.head, &m.new, &|_| false).unwrap();
    assert_eq!(moved, FolderMoveOutcome::Moved);
    assert_eq!(m.f.git.read_ref(BRANCH).unwrap(), Some(m.f.head.clone()));
    let open = m.log()[start..].to_vec();
    assert_eq!(open.len(), 1, "the step was killed with one open intent");
    assert_eq!(open[0].kind, "folder-move");
    assert_eq!(open[0].phase, OpPhase::Intent);
    assert_eq!(open[0].result, None);
    m.move_saved(true).unwrap();
    m.assert_moved();
    assert_eq!(m.refs(), expected_refs);
    let added = m.log()[start..].to_vec();
    assert_eq!(added.len(), 4, "open intent, its recovery and the repeat's Intent and Done");
    assert_eq!(added[0], open[0]);
    assert_eq!(added[1].kind, "folder-move");
    assert_eq!(added[1].op_id, open[0].op_id);
    assert_eq!(added[1].phase, OpPhase::Failed);
    assert_eq!(added[1].result, Some(OpResult::NotMoved { refs: vec![(BRANCH.into(), Some(m.f.head.clone()))] }));
    assert_move_op(&added[2..], &m.f.head, &m.new);
    let after = m.observe();
    m.move_saved(true).unwrap();
    m.assert_moved();
    assert_eq!(m.observe(), after);
}
