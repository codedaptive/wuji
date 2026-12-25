// codechi:test zit
use crate::support::{formatter, op_records, read_file, read_ref, request_target, tree_names, write, Fixture};
use snapshot::{folder_saved_state, snapshot_folder, snapshot_folder_formatted};
use std::path::PathBuf;
use system_memory::Answer;
use wuji_api::{GitFolder, GitObjects, GitRefs};
use wuji_types::{GitError, RefusedFile, SavedState, SnapshotError, SnapshotTarget, StatusPaths};

const CAP: u64 = 64;

#[test]
fn saved_state_tracks_the_snapshot_ref_and_lists_the_refused_new_file_without_moving_ref_or_log() {
    let f = Fixture::new(&[]);
    let state = || {
        let ref_before = read_ref(&f, &f.refname);
        let records_before = op_records(&f);
        let state = folder_saved_state(f.git, &*f.files, &f.target, &[], CAP).unwrap();
        assert_eq!(read_ref(&f, &f.refname), ref_before);
        assert_eq!(op_records(&f), records_before);
        state
    };
    let ref_tree = || f.git.commit_info(&read_ref(&f, &f.refname).unwrap()).unwrap().tree;
    let unsnapped = state();
    snapshot_folder(f.git, &f.log, &*f.files, &f.target, &[], CAP).unwrap();
    let first_tree = ref_tree();
    assert_eq!(unsnapped, SavedState { saved: false, tree: first_tree.clone(), refused: vec![] });
    assert_eq!(state(), SavedState { saved: true, tree: first_tree.clone(), refused: vec![] });
    write(&f, "over-cap.bin", &[b'x'; 100]);
    let refused = RefusedFile { path: PathBuf::from("over-cap.bin"), size: 100, cap: 64 };
    let capped = state();
    assert_eq!(capped, SavedState { saved: true, tree: first_tree.clone(), refused: vec![refused.clone()] });
    assert!(!tree_names(&f, &capped.tree).contains(&"over-cap.bin".to_owned()));
    write(&f, "root.txt", b"changed\n");
    let changed = state();
    assert_ne!(changed.tree, first_tree);
    let outcome = snapshot_folder(f.git, &f.log, &*f.files, &f.target, &[], CAP).unwrap();
    assert_eq!(changed, SavedState { saved: false, tree: ref_tree(), refused: vec![refused] });
    assert_eq!(changed.tree, outcome.tree);
}

#[test]
fn attempt_zero_is_bad_target_for_snapshot_and_saved_state_before_any_ref_log_or_file_write() {
    let f = Fixture::new(&[]);
    let target = request_target("snapshot-zone", Some(0));
    match snapshot_folder(f.git, &f.log, &*f.files, &target, &[], CAP) {
        Err(SnapshotError::BadTarget { reason }) => assert_eq!(reason, "attempt 0 is not 1 or more"),
        other => panic!("snapshot_folder: expected BadTarget, got {other:?}"),
    }
    match folder_saved_state(f.git, &*f.files, &target, &[], CAP) {
        Err(SnapshotError::BadTarget { reason }) => assert_eq!(reason, "attempt 0 is not 1 or more"),
        other => panic!("folder_saved_state: expected BadTarget, got {other:?}"),
    }
    assert!(f.git.list_refs("refs/wuji").unwrap().is_empty());
    assert!(op_records(&f).is_empty());
    assert_eq!(f.git.status_paths(&f.top).unwrap(), StatusPaths::default());
    assert_eq!(read_file(&f, "root.txt"), Some(b"base\n".to_vec()));
}

#[test]
fn a_zone_or_request_that_is_empty_or_holds_a_slash_is_bad_target_before_any_git_or_runner_call() {
    for (row, zone, request, reason) in [
        ("empty zone", "", "request-17", "zone \"\" is empty or holds '/'"),
        ("zone with a slash", "snap/shot", "request-17", "zone \"snap/shot\" is empty or holds '/'"),
        ("empty request", "snapshot-zone", "", "request \"\" is empty or holds '/'"),
        ("request with a slash", "snapshot-zone", "r/1", "request \"r/1\" is empty or holds '/'"),
    ] {
        let f = Fixture::new(&[]);
        let target = SnapshotTarget::Request {
            zone: zone.into(),
            request: request.into(),
            attempt: None,
            actor: "snapshot-caller".into(),
        };
        let run = formatter(&f, Answer::Exited { code: Some(0), stderr: vec![] });
        f.git.fail_once("head", GitError::refusal(vec![], "git must not be read"));
        let files = &*f.files;
        let errors = [
            snapshot_folder(f.git, &f.log, files, &target, &[], CAP).unwrap_err(),
            folder_saved_state(f.git, files, &target, &[], CAP).unwrap_err(),
            snapshot_folder_formatted(f.git, &f.log, files, files, &target, &[], CAP, Some(&run)).unwrap_err(),
        ];
        for error in errors {
            match error {
                SnapshotError::BadTarget { reason: actual } => assert_eq!(actual, reason, "{row}"),
                other => panic!("{row}: expected BadTarget, got {other:?}"),
            }
        }
        assert!(f.git.head(&f.top).is_err(), "{row}: the queued failure was consumed by a git read");
        assert!(files.calls().is_empty(), "{row}");
        assert!(op_records(&f).is_empty(), "{row}");
    }
}

#[test]
fn a_failed_tree_or_previous_snapshot_read_is_the_git_error_and_writes_nothing() {
    for (method, snapped) in [("snapshot_tree_excluding", false), ("read_ref", false), ("commit_info", true)] {
        let f = Fixture::new(&[]);
        if snapped {
            snapshot_folder(f.git, &f.log, &*f.files, &f.target, &[], CAP).unwrap();
        }
        let refs = f.git.list_refs("refs/").unwrap();
        let records = op_records(&f);
        let failure = GitError::refusal(vec![method.into()], "failed");
        f.git.fail_once(method, failure.clone());
        match folder_saved_state(f.git, &*f.files, &f.target, &[], CAP) {
            Err(SnapshotError::Git(error)) => assert_eq!(error, failure, "{method}"),
            other => panic!("{method}: expected Git, got {other:?}"),
        }
        assert_eq!(f.git.list_refs("refs/").unwrap(), refs, "{method}");
        assert_eq!(op_records(&f), records, "{method}");
    }
}
