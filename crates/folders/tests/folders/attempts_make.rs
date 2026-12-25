// codechi:test zit
use super::attempt_support::{make, try_ref, Attempts, REQ_REF};
use super::maintenance_support::records;
use crate::support::{assert_branch_op, assert_ordinary, folder_log, set_ref, setup, Fixture};
use crate::FOLDERS_WAIT;
use folders::make::read_folder_record;
use folders::make_attempts_waiting;
use folders::record::record_path;
use std::io::ErrorKind;
use system_memory::Method;
use wuji_types::{FolderError, FolderKind, FolderRecord, GitError, LockError, LockName, LockRecord};
use wuji_api::{FileSystem, GitFolder, GitRefs, GitRepo};

fn expected(a: &Attempts, k: u32) -> FolderRecord {
    FolderRecord {
        kind: FolderKind::Attempt(k), zone: "red".into(), request: Some("one".into()), base: a.f.head.clone(),
        work_order_paths: vec!["kit/zone".into()], needed_paths: vec![], parent: Some("req/red/one".into()),
    }
}

#[test]
fn three_attempts_sit_beside_the_request_branch_each_on_its_try_branch_at_the_request_tip_with_one_op_each() {
    let a = Attempts::new();
    let start = records(&a.f).len();
    let made = a.make(3).unwrap();
    assert_eq!(made, vec![expected(&a, 1), expected(&a, 2), expected(&a, 3)]);
    assert_eq!(a.f.git.read_ref(REQ_REF).unwrap(), Some(a.f.head.clone()));
    for k in 1..=3 {
        let folder = a.dir.join(format!("try-{k}"));
        assert_eq!(a.f.git.read_ref(&try_ref(k)).unwrap(), Some(a.f.head.clone()));
        assert_ordinary(&a.f, &folder, &format!("try/red/one/{k}"), &a.f.head, &["kit/zone"]);
        let git_dir = a.f.git.git_dir(&folder).unwrap();
        assert_eq!(read_folder_record(&*a.f.files, &git_dir).unwrap(), Some(expected(&a, k)));
        assert_eq!(a.f.files.read(&git_dir.join("locked")).unwrap().unwrap(), b"ccwuji folder\n");
        let volume = a.f.files.volume_of(&folder).unwrap();
        let bytes = a.f.files.read(&folders::record::record_path(&git_dir)).unwrap().unwrap();
        let record = String::from_utf8(bytes).unwrap();
        assert!(record.contains(&format!("\"parent\":\"req/red/one\",\"volume\":\"{volume}\"")), "{record}");
    }
    let ops = records(&a.f);
    assert_eq!(ops.len(), start + 6);
    for (k, pair) in (1..=3).zip(ops[start..].chunks_exact(2)) {
        assert_branch_op(pair, &format!("try/red/one/{k}"), &a.f.head);
    }
}

#[test]
fn a_repeat_makes_nothing_new_and_returns_the_same_records() {
    let a = Attempts::with(2);
    let before = a.state();
    assert_eq!(a.make(2).unwrap(), vec![expected(&a, 1), expected(&a, 2)]);
    assert_eq!(a.state(), before);
}

#[test]
fn zero_attempts_is_plan_with_nothing_made() {
    let a = Attempts::new();
    let before = a.state();
    assert!(matches!(a.make(0), Err(FolderError::Plan(_))));
    assert_eq!(a.state(), before);
    assert!(a.f.files.entry(&a.dir).unwrap().is_none());
}

#[test]
fn a_missing_request_branch_is_request_branch_missing_with_nothing_made() {
    let f = Fixture::new();
    let dir = f.top.join("attempts");
    match make(&f, &dir, 2) {
        Err(FolderError::RequestBranchMissing { branch }) => assert_eq!(branch, "req/red/one"),
        other => panic!("expected RequestBranchMissing, got {other:?}"),
    }
    assert!(f.files.entry(&dir).unwrap().is_none());
    assert_eq!(f.git.read_ref(&try_ref(1)).unwrap(), None);
    assert_eq!(f.git.worktree_list().unwrap().len(), 1);
    assert!(records(&f).is_empty());
    super::maintenance_support::caller(&f, || Ok(())).unwrap();
}

#[test]
fn a_folders_lock_held_by_a_live_pid_is_lock_with_nothing_made_and_the_holder_untouched() {
    let a = Attempts::new();
    let holder = LockRecord { start: None, pid: 1, host: "memory".into(), key: "other-command".into(), since: 123 };
    a.f.log.hold_lock(&LockName::Folders, holder.clone());
    let before = a.state();
    for _ in 0..2 {
        match folders::make_attempts_waiting(&setup(&a.f, &a.dir), folder_log!(a.f), "red", "one", &["kit/zone".into()], 2, crate::NO_WAIT) {
            Err(wuji_types::AttemptsStopped {
                refusal: Some(FolderError::Lock(LockError::Held { holder: actual, .. })),
                checkouts,
                made: 0,
            }) => {
                assert!(checkouts.is_empty());
                assert_eq!(actual, holder);
            }
            other => panic!("expected Lock, got {other:?}"),
        }
        assert_eq!(a.state(), before);
        assert!(a.f.files.entry(&a.dir).unwrap().is_none());
    }
}

struct RefusalRow {
    case: &'static str,
    paths: &'static [&'static str],
    floor: u64,
    arrange: fn(&Attempts),
    refused: fn(&Attempts, &FolderError) -> bool,
}

#[test]
fn a_refusal_at_the_first_attempt_names_its_cause_and_makes_nothing() {
    let rows = [
        RefusalRow {
            case: "no paths", paths: &[], floor: 0, arrange: |_| {},
            refused: |_, error| matches!(error, FolderError::Plan(_)),
        },
        RefusalRow {
            case: "dot inside a path", paths: &["kit/./zone"], floor: 0, arrange: |_| {},
            refused: |_, error| matches!(error, FolderError::Plan(_)),
        },
        RefusalRow {
            case: "another record at the path", paths: &["needed"], floor: 0,
            arrange: |a| { a.make(1).unwrap(); },
            refused: |a, error| matches!(error, FolderError::DifferentFolder { path, existing }
                if *path == a.folder(1) && *existing == expected(a, 1)),
        },
        RefusalRow {
            case: "try branch checked out elsewhere", paths: &["kit/zone"], floor: 0,
            arrange: |a| {
                let held = a.f.top.join("held");
                set_ref(a.f.git, &try_ref(1), None, &a.f.head);
                a.f.git.worktree_add(&held, &a.f.head, None).unwrap();
                a.f.git.put_on_branch(&held, &try_ref(1), None).unwrap();
            },
            refused: |a, error| matches!(error, FolderError::BranchCheckedOut { branch, path }
                if branch == "try/red/one/1" && *path == a.f.top.join("held")),
        },
        RefusalRow {
            case: "free space unreadable", paths: &["kit/zone"], floor: 0,
            arrange: |a| a.f.files.fail_once(Method::FreeBytes, ErrorKind::PermissionDenied.into()),
            refused: |a, error| matches!(error, FolderError::DiskProbe { path, reason }
                if *path == a.f.top && reason == "permission denied"),
        },
        RefusalRow {
            case: "below the floor", paths: &["kit/zone"], floor: 10_000,
            arrange: |a| a.f.files.set_free_bytes(a.f.files.volume_of(&a.f.top).unwrap(), 5000),
            refused: |_, error| matches!(error, FolderError::BelowFloor(below)
                if (below.free, below.floor, below.sweep.bytes) == (5000, 10_000, 1234)),
        },
    ];
    for RefusalRow { case, paths, floor, arrange, refused } in rows {
        let a = Attempts::new();
        arrange(&a);
        let before = a.state();
        let files = a.f.files.tree();
        let mut s = setup(&a.f, &a.dir);
        s.floor_bytes = floor;
        let paths: Vec<String> = paths.iter().map(|path| (*path).into()).collect();
        let stopped = make_attempts_waiting(&s, folder_log!(a.f), "red", "one", &paths, 2, FOLDERS_WAIT).unwrap_err();
        assert!(stopped.refusal.as_ref().is_some_and(|error| refused(&a, error)), "{case}: {stopped:?}");
        assert_eq!(stopped.made, 0, "{case}");
        assert!(stopped.checkouts.is_empty(), "{case}: {stopped:?}");
        assert_eq!(a.state(), before, "{case}");
        assert_eq!(a.f.files.tree(), files, "{case}");
    }
}

fn interrupted() -> GitError {
    GitError::refusal(vec!["sparse_set".into()], "interrupted")
}

struct CheckoutRow {
    case: &'static str,
    repeat: bool,
    arrange: fn(&Attempts),
    refused: fn(&Attempts, &FolderError) -> bool,
}

#[test]
fn a_failed_checkout_is_listed_with_its_attempt_and_the_next_attempt_is_still_checked_out() {
    let rows = [
        CheckoutRow {
            case: "first sparse_set", repeat: false,
            arrange: |a| a.f.git.fail_once("sparse_set", interrupted()),
            refused: |_, error| matches!(error, FolderError::Git(actual) if *actual == interrupted()),
        },
        CheckoutRow {
            case: "refill", repeat: true,
            arrange: |a| a.f.git.fail_once("sparse_set", interrupted()),
            refused: |_, error| matches!(error, FolderError::Git(actual) if *actual == interrupted()),
        },
        CheckoutRow {
            case: "record gone", repeat: true,
            arrange: |a| a.f.files.vanish_before_read(&record_path(&a.f.git.git_dir(&a.folder(1)).unwrap()), 2),
            refused: |a, error| matches!(error, FolderError::RemovedMeanwhile { folder } if *folder == a.folder(1)),
        },
    ];
    for CheckoutRow { case, repeat, arrange, refused } in rows {
        let a = Attempts::new();
        let file = |k| a.folder(k).join("kit/zone/file");
        if repeat {
            a.make(2).unwrap();
            for k in 1..=2 { assert!(a.f.files.remove_file(&file(k)).unwrap(), "{case}"); }
        }
        arrange(&a);
        let stopped = make_attempts_waiting(&setup(&a.f, &a.dir), folder_log!(a.f), "red", "one", &["kit/zone".into()], 2, FOLDERS_WAIT).unwrap_err();
        assert!(stopped.refusal.is_none(), "{case}: {stopped:?}");
        assert_eq!(stopped.made, 2, "{case}");
        assert!(matches!(stopped.checkouts.as_slice(), [(1, error)] if refused(&a, error)), "{case}: {stopped:?}");
        for (k, checked_out) in [(1, false), (2, true)] {
            assert_eq!(a.f.git.read_ref(&try_ref(k)).unwrap(), Some(a.f.head.clone()), "{case}: {k}");
            assert_eq!(a.f.files.entry(&file(k)).unwrap().is_some(), checked_out, "{case}: {k}");
        }
    }
}
