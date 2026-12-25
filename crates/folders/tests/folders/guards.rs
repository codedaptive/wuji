// codechi:test zit
use super::maintenance_support::{records, refs};
use crate::support::{folder_log, set_ref, setup, Fixture};
use crate::{FOLDERS_WAIT, NO_WAIT};
use folders::{make_request_folder_waiting, make_zone_folder_waiting};
use wuji_types::{FolderError, LockError, LockName, LockRecord};
use std::time::Duration;
use wuji_api::{FileSystem, GitFolder, LogOps};

fn assert_unlocked(f: &Fixture) {
    f.log.with_lock_waiting(&LockName::Folders, "check-release", Duration::ZERO, || Ok::<_, ()>(())).unwrap();
}

#[test]
fn caller_floor_above_free_disk_refuses_before_branch_or_worktree_creation() {
    for request in [false, true] {
        let f = Fixture::new();
        if request { set_ref(f.git, "refs/heads/zone/red", None, &f.head); }
        f.files.set_free_bytes(f.files.volume_of(&f.top).unwrap(), 5000);
        let path = f.top.join("not-made");
        let mut s = setup(&f, &path);
        s.floor_bytes = 10_000;
        let before = refs(f.git);
        let error = if request { make_request_folder_waiting(&s, folder_log!(f), "red", "one", &["kit/zone".into()], FOLDERS_WAIT) }
            else { make_zone_folder_waiting(&s, folder_log!(f), "red", &["kit/zone".into()], Some(&f.head), FOLDERS_WAIT) }.unwrap_err();
        let text = error.to_string();
        assert!(text.contains("1234") && text.contains("fixture sweep estimate"), "{text}");
        match error {
            FolderError::BelowFloor(below) => {
                assert_eq!(below.floor, 10_000);
                assert_eq!(below.free, 5000);
                assert_eq!(below.sweep.bytes, 1234);
                assert_eq!(below.sweep.reason.as_deref(), Some("fixture sweep estimate"));
            }
            other => panic!("expected BelowFloor: {other:?}"),
        }
        assert!(f.files.entry(&path).unwrap().is_none());
        assert_eq!(f.git.worktree_list().unwrap().len(), 1);
        assert_eq!(refs(f.git), before);
        assert!(records(&f).is_empty());
        assert_unlocked(&f);
    }
}

#[test]
fn make_refuses_a_plain_worktree_or_failed_space_probe_before_creating_a_branch() {
    for request in [false, true] {
        for plain in [false, true] {
            let f = Fixture::new();
            if request { set_ref(f.git, "refs/heads/zone/red", None, &f.head); }
            let path = f.top.join("missing/folder");
            if plain {
                f.git.worktree_add(&path, &f.head, None).unwrap();
            } else {
                f.files.fail_once(system_memory::Method::FreeBytes, std::io::Error::other("probe unavailable"));
            }
            let before = refs(f.git);
            let worktrees = f.git.worktree_list().unwrap();
            let s = setup(&f, &path);
            let result = if request {
                make_request_folder_waiting(&s, folder_log!(f), "red", "one", &["kit/zone".into()], FOLDERS_WAIT)
            } else {
                make_zone_folder_waiting(&s, folder_log!(f), "red", &["kit/zone".into()], Some(&f.head), FOLDERS_WAIT)
            };
            match (plain, result) {
                (true, Err(FolderError::NotAFolder { path: actual, .. })) => assert_eq!(actual, path),
                (false, Err(FolderError::DiskProbe { path: probe, reason })) => {
                    assert_eq!(probe, f.top);
                    assert_eq!(reason, "probe unavailable");
                }
                (_, other) => panic!("request={request} plain={plain}: {other:?}"),
            }
            assert_eq!(refs(f.git), before);
            assert_eq!(f.git.worktree_list().unwrap(), worktrees);
            assert!(records(&f).is_empty());
        }
    }
}

#[test]
fn live_folders_holder_refuses_both_makes_without_touching_holder_or_creating_anything() {
    let f = Fixture::new();
    set_ref(f.git, "refs/heads/zone/red", None, &f.head);
    let holder = LockRecord { start: None, pid: 42, host: "other-host".into(), key: "other-command".into(), since: 123 };
    f.log.hold_lock(&LockName::Folders, holder.clone());
    let zone = f.top.join("not-zone");
    let req = f.top.join("not-request");
    let before = refs(f.git);
    let first = make_zone_folder_waiting(&setup(&f, &zone), folder_log!(f), "blocked", &["kit/zone".into()], Some(&f.head), NO_WAIT).unwrap_err();
    let second = make_request_folder_waiting(&setup(&f, &req), folder_log!(f), "red", "one", &["kit/zone".into()], NO_WAIT).unwrap_err();
    for error in [first, second] {
        let text = error.to_string();
        assert!(text.contains("other-command"), "{text}");
        match error {
            FolderError::Lock(LockError::Held { holder: actual, .. }) => assert_eq!(actual, holder),
            other => panic!("expected held folders lock: {other:?}"),
        }
    }
    assert!(f.files.entry(&zone).unwrap().is_none() && f.files.entry(&req).unwrap().is_none());
    assert_eq!(refs(f.git), before);
    assert_eq!(f.git.worktree_list().unwrap().len(), 1);
    assert!(records(&f).is_empty());
}

#[test]
fn branch_already_checked_out_elsewhere_refuses_naming_its_worktree_without_a_new_op() {
    let f = Fixture::new();
    set_ref(f.git, "refs/heads/zone/red", None, &f.head);
    let held = f.top.join("held-worktree");
    f.git.worktree_add(&held, &f.head, None).unwrap();
    f.git.put_on_branch(&held, "refs/heads/zone/red", None).unwrap();
    f.git.worktree_fill(&held).unwrap();
    let path = f.top.join("not-made");
    let before = refs(f.git);
    let error = make_zone_folder_waiting(&setup(&f, &path), folder_log!(f), "red", &["kit/zone".into()], None, FOLDERS_WAIT).unwrap_err();
    match error {
        FolderError::BranchCheckedOut { branch, path: actual } => {
            assert_eq!(branch, "zone/red");
            assert_eq!(actual, held);
        }
        other => panic!("expected checked-out branch: {other:?}"),
    }
    assert!(f.files.entry(&path).unwrap().is_none());
    let status = f.git.status_paths(&held).unwrap();
    assert!(status.changed.is_empty() && status.untracked.is_empty(), "{status:?}");
    assert_eq!(f.git.worktree_list().unwrap().len(), 2);
    assert_eq!(refs(f.git), before);
    assert!(records(&f).is_empty());
    assert_unlocked(&f);
}
