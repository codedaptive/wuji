// codechi:test rit
use crate::support::{assert_snapshot_written, blob, commit, op_records, read_file, read_ref, tree_names, write, Fixture};
use snapshot::{folder_saved_state, snapshot_folder};
use wuji_api::{GitObjects, GitRefs};
use wuji_types::{GitError, OpPhase, OpResult, OplogError, RefMove, SnapshotError, DEFAULT_SIZE_CAP};

#[test]
fn first_snapshot_saves_tree_parent_trailers_ref_and_attributed_op() {
    let f = Fixture::new(&[]);
    f.log.set_unix_now(1_800_000_000);
    assert!(!folder_saved_state(f.git, &*f.files, &f.target, &[], DEFAULT_SIZE_CAP).unwrap().saved);
    assert!(op_records(&f).is_empty());
    write(&f, "root.txt", b"first change\n");
    write(&f, "new.txt", b"new file\n");
    let saved = snapshot_folder(f.git, &f.log, &*f.files, &f.target, &[], DEFAULT_SIZE_CAP).unwrap();
    assert!(saved.written);
    assert!(saved.refused.is_empty());
    assert_eq!(saved.formatted, None);
    assert_eq!(tree_names(&f, &saved.tree), ["new.txt", "root.txt"]);
    assert_eq!(blob(&f, &saved.tree, "root.txt"), b"first change\n");
    assert_eq!(blob(&f, &saved.tree, "new.txt"), b"new file\n");
    let info = f.git.commit_info(&saved.commit).unwrap();
    assert_eq!(info.tree, saved.tree);
    assert_eq!(info.parents, vec![f.head.clone()]);
    assert_eq!(info.message, "snapshot\n\nWuji-Request: request-17\nWuji-Zone: snapshot-zone\n");
    let refname = "refs/wuji/snap/snapshot-zone/request-17";
    assert_eq!(read_ref(&f, refname), Some(saved.commit.clone()));
    assert_eq!(f.git.rev_parse("HEAD").unwrap(), Some(f.head.clone()));
    let records = op_records(&f);
    assert_eq!(records.len(), 2);
    assert_eq!(records[0].phase, OpPhase::Intent);
    assert_eq!(records[0].result, None);
    assert_eq!(records[1].phase, OpPhase::Done);
    assert_eq!(records[1].result, Some(OpResult::Moved));
    for record in &records {
        assert_eq!(record.kind, "snapshot");
        assert_eq!(record.reason, "snapshot");
        assert_eq!(record.actor, "snapshot-caller");
        assert_eq!(record.at, 1_800_000_000);
        assert_eq!(record.moves, vec![RefMove { refname: refname.into(), old: None, new: saved.commit.clone() }]);
        assert!(!record.op_id.is_empty());
    }
    assert_eq!(records[0].op_id, records[1].op_id);
    assert_eq!(records[0].key, records[1].key);
    assert!(folder_saved_state(f.git, &*f.files, &f.target, &[], DEFAULT_SIZE_CAP).unwrap().saved);
    assert_eq!(op_records(&f), records);
}

#[test]
fn unchanged_folder_writes_nothing_and_a_changed_one_chains_head_and_previous() {
    let f = Fixture::new(&[]);
    let first = snapshot_folder(f.git, &f.log, &*f.files, &f.target, &[], DEFAULT_SIZE_CAP).unwrap();
    let records_before = op_records(&f);
    let refs_before = f.git.list_refs("refs/").unwrap();
    let again = snapshot_folder(f.git, &f.log, &*f.files, &f.target, &[], DEFAULT_SIZE_CAP).unwrap();
    assert!(!again.written);
    assert_eq!(again.commit, first.commit);
    assert_eq!(again.tree, first.tree);
    assert!(again.refused.is_empty());
    assert_eq!(op_records(&f), records_before);
    assert_eq!(f.git.list_refs("refs/").unwrap(), refs_before);
    write(&f, "root.txt", b"second change\n");
    assert!(!folder_saved_state(f.git, &*f.files, &f.target, &[], DEFAULT_SIZE_CAP).unwrap().saved);
    assert_eq!(op_records(&f), records_before);
    let second = snapshot_folder(f.git, &f.log, &*f.files, &f.target, &[], DEFAULT_SIZE_CAP).unwrap();
    assert!(second.written);
    assert_ne!(second.commit, first.commit);
    assert_eq!(blob(&f, &second.tree, "root.txt"), b"second change\n");
    assert_eq!(f.git.commit_info(&second.commit).unwrap().parents, vec![f.head.clone(), first.commit.clone()]);
    assert_eq!(read_ref(&f, &f.refname), Some(second.commit.clone()));
    let records = op_records(&f);
    assert_eq!(records.len(), 4);
    assert_eq!(records[2].phase, OpPhase::Intent);
    assert_eq!(records[3].phase, OpPhase::Done);
    assert_eq!(records[3].result, Some(OpResult::Moved));
    assert_eq!(records[3].moves, vec![RefMove { refname: f.refname.clone(), old: Some(first.commit), new: second.commit }]);
    assert!(folder_saved_state(f.git, &*f.files, &f.target, &[], DEFAULT_SIZE_CAP).unwrap().saved);
}

#[test]
fn snapshot_after_head_advances_takes_the_new_head_then_the_previous_snapshot() {
    let f = Fixture::new(&[]);
    let first = snapshot_folder(f.git, &f.log, &*f.files, &f.target, &[], DEFAULT_SIZE_CAP).unwrap();
    write(&f, "root.txt", b"committed change\n");
    let advanced = commit(&f, "advance");
    let second = snapshot_folder(f.git, &f.log, &*f.files, &f.target, &[], DEFAULT_SIZE_CAP).unwrap();
    assert!(second.written);
    assert_eq!(second.tree, f.git.tree_of(&advanced).unwrap());
    assert_eq!(f.git.commit_info(&second.commit).unwrap().parents, vec![advanced.clone(), first.commit]);
    assert_eq!(f.git.rev_parse("HEAD").unwrap(), Some(advanced));
    assert_eq!(read_ref(&f, &f.refname), Some(second.commit));
}

#[test]
fn first_snapshot_of_an_untouched_folder_is_written_with_the_head_tree() {
    let f = Fixture::new(&[]);
    let saved = snapshot_folder(f.git, &f.log, &*f.files, &f.target, &[], DEFAULT_SIZE_CAP).unwrap();
    assert_snapshot_written(&f, &saved, &f.head);
    assert_eq!(saved.tree, f.git.tree_of(&f.head).unwrap());
    assert_eq!(tree_names(&f, &saved.tree), ["root.txt"]);
}

#[test]
fn a_failed_repository_tree_ref_or_commit_step_is_the_git_error_and_writes_no_snapshot() {
    for method in ["head", "snapshot_tree_excluding", "read_ref", "commit_tree"] {
        let f = Fixture::new(&[]);
        write(&f, "root.txt", b"work to keep\n");
        let failure = GitError::refusal(vec![method.into()], "failed");
        f.git.fail_once(method, failure.clone());
        match snapshot_folder(f.git, &f.log, &*f.files, &f.target, &[], DEFAULT_SIZE_CAP) {
            Err(SnapshotError::Git(error)) => assert_eq!(error, failure, "{method}"),
            other => panic!("{method}: expected Git, got {other:?}"),
        }
        assert_eq!(read_ref(&f, &f.refname), None, "{method}");
        assert!(op_records(&f).is_empty(), "{method}");
        assert_eq!(f.git.rev_parse("HEAD").unwrap(), Some(f.head.clone()), "{method}");
        assert_eq!(read_file(&f, "root.txt"), Some(b"work to keep\n".to_vec()), "{method}");
    }
}

#[test]
fn a_failed_snapshot_apply_is_the_oplog_error_and_leaves_the_ref_unmoved() {
    let f = Fixture::new(&[]);
    write(&f, "root.txt", b"work to keep\n");
    f.log.fail_once("apply", OplogError::UnknownOp { op_id: "missing".into() });
    match snapshot_folder(f.git, &f.log, &*f.files, &f.target, &[], DEFAULT_SIZE_CAP) {
        Err(SnapshotError::Oplog(OplogError::UnknownOp { op_id })) => assert_eq!(op_id, "missing"),
        other => panic!("expected Oplog, got {other:?}"),
    }
    assert_eq!(read_ref(&f, &f.refname), None);
    assert!(op_records(&f).is_empty());
    assert_eq!(read_file(&f, "root.txt"), Some(b"work to keep\n".to_vec()));
}
