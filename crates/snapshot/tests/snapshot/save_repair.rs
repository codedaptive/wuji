// codechi:test rit
use crate::support::{blob, op_records, read_file, read_ref, remove, tree_names, write, Fixture};
use snapshot::{save, SaveError, SaveRule, SnapshotError, DEFAULT_SIZE_CAP};
use wuji_api::{GitFolder, GitObjects, GitRefs};
use wuji_types::{GitError, OpPhase, OpResult, StatusPaths};

#[test]
fn a_save_after_index_not_set_repairs_the_stale_index_with_no_commit_ref_or_log_movement() {
    let f = Fixture::new(&[("removed.txt", b"old tracked file\n")]);
    write(&f, "root.txt", b"new saved bytes\n");
    write(&f, "added.txt", b"added saved bytes\n");
    remove(&f, "removed.txt");
    let old_index = f.git.index_tree(&f.top).unwrap();
    let failure = GitError::refusal(vec![], "index.lock exists");
    f.git.fail_once("set_index", failure.clone());
    let commit = match save(f.git, &f.log, &*f.files, &f.target, "Save before index repair", &[], DEFAULT_SIZE_CAP, &SaveRule::default()).unwrap_err() {
        SaveError::Snapshot(SnapshotError::IndexNotSet { commit, error }) => {
            assert_eq!(error, failure);
            commit
        }
        other => panic!("expected IndexNotSet, got {other:?}"),
    };
    assert_eq!(f.git.rev_parse("HEAD").unwrap(), Some(commit.clone()));
    let info = f.git.commit_info(&commit).unwrap();
    assert_eq!(info.parents, vec![f.head.clone()]);
    assert_eq!(tree_names(&f, &info.tree), ["added.txt", "root.txt"]);
    assert_eq!(blob(&f, &info.tree, "root.txt"), b"new saved bytes\n");
    assert_eq!(blob(&f, &info.tree, "added.txt"), b"added saved bytes\n");
    assert_eq!(f.git.index_tree(&f.top).unwrap(), old_index);
    assert_ne!(f.git.status_paths(&f.top).unwrap(), StatusPaths::default());
    let refs = f.git.list_refs("refs/").unwrap();
    let records = op_records(&f);
    assert_eq!(records.len(), 4);
    assert_eq!(records[3].kind, "save");
    assert_eq!(records[3].phase, OpPhase::Done);
    assert_eq!(records[3].result, Some(OpResult::Moved));
    assert_eq!(records[3].moves[0].new, commit);
    let repaired = save(f.git, &f.log, &*f.files, &f.target, "Retry without new history", &[], DEFAULT_SIZE_CAP, &SaveRule::default()).unwrap();
    assert!(!repaired.written);
    assert_eq!(repaired.commit, commit);
    assert_eq!(repaired.tree, info.tree);
    assert!(repaired.change_id.is_none());
    assert!(repaired.refused.is_empty());
    assert!(repaired.saved.is_empty());
    assert_eq!(f.git.index_tree(&f.top).unwrap(), info.tree);
    assert_eq!(f.git.status_paths(&f.top).unwrap(), StatusPaths::default());
    assert_eq!(f.git.list_refs("refs/").unwrap(), refs);
    assert_eq!(op_records(&f), records);
    assert_eq!(read_file(&f, "root.txt"), Some(b"new saved bytes\n".to_vec()));
    assert_eq!(read_file(&f, "added.txt"), Some(b"added saved bytes\n".to_vec()));
    assert_eq!(read_file(&f, "removed.txt"), None);
}

#[test]
fn an_unchanged_save_whose_index_step_fails_is_index_not_set_naming_head_and_writes_no_commit() {
    let f = Fixture::new(&[]);
    let failure = GitError::refusal(vec![], "index.lock exists");
    f.git.fail_once("set_index", failure.clone());
    match save(f.git, &f.log, &*f.files, &f.target, "Nothing new", &[], DEFAULT_SIZE_CAP, &SaveRule::default()).unwrap_err() {
        SaveError::Snapshot(SnapshotError::IndexNotSet { commit, error }) => {
            assert_eq!(commit, f.head);
            assert_eq!(error, failure);
        }
        other => panic!("expected IndexNotSet, got {other:?}"),
    }
    assert_eq!(read_ref(&f, "refs/heads/main"), Some(f.head.clone()));
    assert_eq!(f.git.rev_parse("HEAD").unwrap(), Some(f.head.clone()));
    let records = op_records(&f);
    assert_eq!(records.len(), 2);
    assert!(records.iter().all(|record| record.kind == "snapshot"));
}
