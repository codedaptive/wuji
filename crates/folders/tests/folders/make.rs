// codechi:test zit
use super::maintenance_support::{edit_volume, records};
use crate::support::{assert_branch_op, assert_ordinary, commit, folder_log, set_ref, setup, write, Fixture};
use crate::FOLDERS_WAIT;
use folders::make::read_folder_record;
use folders::record::record_path;
use folders::{make_request_folder_waiting, make_zone_folder_waiting};
use wuji_types::{FolderError, FolderKind, FolderRecord, LockName};
use std::{io::ErrorKind, time::Duration};
use wuji_api::{FileSystem, GitFolder, GitRefs, GitRepo, LogOps};

fn assert_unlocked(f: &Fixture) {
    f.log.with_lock_waiting(&LockName::Folders, "check-release", Duration::ZERO, || Ok::<_, ()>(())).unwrap();
}

#[test]
fn make_request_refuses_an_unreadable_destination_without_making_a_worktree() {
    let f = Fixture::new();
    set_ref(f.git, "refs/heads/zone/red", None, &f.head);
    let path = f.top.join("unreadable");
    f.files.fail_entry_at(&path, ErrorKind::PermissionDenied);
    let result = make_request_folder_waiting(&setup(&f, &path), folder_log!(f), "red", "one", &["kit/zone".into()], FOLDERS_WAIT);
    assert!(matches!(result, Err(FolderError::Io { path: ref at, ref source })
        if *at == path && source.kind() == ErrorKind::PermissionDenied), "{result:?}");
    assert!(f.git.worktree_list().unwrap().iter().all(|worktree| worktree.path != path));
    assert_eq!(f.git.read_ref("refs/heads/req/red/one").unwrap(), None);
}

#[test]
fn missing_zone_and_request_branches_are_logged_and_folders_have_exact_records_and_cones() {
    let f = Fixture::new();
    f.files.set_volume(&f.top, 42);
    let zone_path = f.top.join("zone-folder");
    let paths = ["kit/zone/".into(), "kit/dependency".into(), "kit/zone".into()];
    let zone = make_zone_folder_waiting(&setup(&f, &zone_path), folder_log!(f), "red", &paths, Some(&f.head), FOLDERS_WAIT).unwrap();
    let expected = FolderRecord {
        kind: FolderKind::Zone, zone: "red".into(), request: None, base: f.head.clone(),
        work_order_paths: vec!["kit/dependency".into(), "kit/zone".into()], needed_paths: vec![], parent: None,
    };
    assert_eq!(zone, expected);
    assert_ordinary(&f, &zone_path, "zone/red", &f.head, &["kit/dependency", "kit/zone"]);
    assert_eq!(f.files.read(&zone_path.join("kit/dependency/file")).unwrap().unwrap(), b"dependency\n");
    assert_eq!(f.files.read(&zone_path.join("kit/zone/file")).unwrap().unwrap(), b"zone\n");
    assert!(f.files.entry(&zone_path.join("needed")).unwrap().is_none());
    let zone_dir = f.git.git_dir(&zone_path).unwrap();
    assert_eq!(record_path(&zone_dir), zone_dir.join("wuji-folder.json"));
    assert_eq!(read_folder_record(&*f.files, &zone_dir).unwrap(), Some(expected));
    assert!(f.files.read(&record_path(&zone_dir)).unwrap().unwrap().ends_with(b"\n"));
    assert!(f.files.entry(&zone_dir.join("wuji-folder.json.tmp")).unwrap().is_none());
    let req_path = f.top.join("request-folder");
    let request = make_request_folder_waiting(&setup(&f, &req_path), folder_log!(f), "red", "one", &["kit/zone".into()], FOLDERS_WAIT).unwrap();
    let expected = FolderRecord {
        kind: FolderKind::Request, zone: "red".into(), request: Some("one".into()), base: f.head.clone(),
        work_order_paths: vec!["kit/zone".into()], needed_paths: vec![], parent: Some("zone/red".into()),
    };
    assert_eq!(request, expected);
    assert_ordinary(&f, &req_path, "req/red/one", &f.head, &["kit/zone"]);
    assert!(f.files.entry(&req_path.join("kit/dependency")).unwrap().is_none());
    assert_eq!(read_folder_record(&*f.files, &f.git.git_dir(&req_path).unwrap()).unwrap(), Some(expected));
    for (folder, parent) in [(&zone_path, "null"), (&req_path, "\"zone/red\"")] {
        let dir = f.git.git_dir(folder).unwrap();
        assert_eq!(f.files.read(&dir.join("locked")).unwrap().unwrap(), b"ccwuji folder\n");
        let record = String::from_utf8(f.files.read(&record_path(&dir)).unwrap().unwrap()).unwrap();
        assert!(record.contains(&format!("\"parent\":{parent},\"volume\":\"42\"")), "{record}");
    }
    assert_eq!(f.git.read_ref("refs/heads/zone/red").unwrap(), Some(f.head.clone()));
    assert_eq!(f.git.read_ref("refs/heads/req/red/one").unwrap(), Some(f.head.clone()));
    let log = f.log.read_op_log().unwrap();
    assert!(log.torn_lines.is_empty());
    assert_eq!(log.records.len(), 4);
    assert_branch_op(&log.records[..2], "zone/red", &f.head);
    assert_branch_op(&log.records[2..], "req/red/one", &f.head);
    assert_unlocked(&f);
}

#[test]
fn refill_of_legacy_zone_and_request_does_not_add_volume_or_lock() {
    for request in [false, true] {
        let f = Fixture::new();
        if request { set_ref(f.git, "refs/heads/zone/red", None, &f.head); }
        let path = f.top.join("folder");
        let s = setup(&f, &path);
        let paths = ["kit/zone".into()];
        if request { make_request_folder_waiting(&s, folder_log!(f), "red", "one", &paths, FOLDERS_WAIT).unwrap(); }
        else { make_zone_folder_waiting(&s, folder_log!(f), "red", &paths, Some(&f.head), FOLDERS_WAIT).unwrap(); }
        let dir = f.git.git_dir(&path).unwrap();
        assert!(f.files.remove_file(&dir.join("locked")).unwrap());
        let record_file = record_path(&dir);
        edit_volume(&f, &record_file, 0, None);
        let legacy = f.files.read(&record_file).unwrap().unwrap();
        if request { make_request_folder_waiting(&s, folder_log!(f), "red", "one", &paths, FOLDERS_WAIT).unwrap(); }
        else { make_zone_folder_waiting(&s, folder_log!(f), "red", &paths, Some(&f.head), FOLDERS_WAIT).unwrap(); }
        assert!(f.files.entry(&dir.join("locked")).unwrap().is_none(), "request={request}");
        assert_eq!(f.files.read(&record_file).unwrap().unwrap(), legacy, "request={request}");
    }
}

#[test]
fn existing_zone_uses_current_tip_ignores_start_and_request_is_cut_from_newest_zone_commit() {
    let f = Fixture::new();
    write(&f, &f.top, "kit/zone/file", b"new zone tip\n");
    let tip = commit(&f, &f.top, "new tip");
    assert_ne!(tip, f.head);
    set_ref(f.git, "refs/heads/zone/red", None, &tip);
    let zone_path = f.top.join("zone-folder");
    let record = make_zone_folder_waiting(&setup(&f, &zone_path), folder_log!(f), "red", &["kit/zone".into()], Some(&f.head), FOLDERS_WAIT).unwrap();
    assert_eq!(record.base, tip);
    assert_ordinary(&f, &zone_path, "zone/red", &tip, &["kit/zone"]);
    assert!(records(&f).is_empty());
    write(&f, &zone_path, "kit/zone/file", b"newest zone tip\n");
    let newest = commit(&f, &zone_path, "zone advances");
    assert_ne!(newest, tip);
    let req_path = f.top.join("request-folder");
    let record = make_request_folder_waiting(&setup(&f, &req_path), folder_log!(f), "red", "one", &["kit/zone".into()], FOLDERS_WAIT).unwrap();
    assert_eq!(record.base, newest);
    assert_ordinary(&f, &req_path, "req/red/one", &newest, &["kit/zone"]);
    assert_eq!(f.files.read(&req_path.join("kit/zone/file")).unwrap().unwrap(), b"newest zone tip\n");
    let log = f.log.read_op_log().unwrap();
    assert_branch_op(&log.records, "req/red/one", &newest);
}

#[test]
fn pattern_path_refuses_both_make_variants_before_any_write() {
    for request in [false, true] {
        let f = Fixture::new();
        if request {
            set_ref(f.git, "refs/heads/zone/red", None, &f.head);
        }
        let path = f.top.join("not-made");
        let s = setup(&f, &path);
        let paths = ["a*".into()];
        let result = if request {
            make_request_folder_waiting(&s, folder_log!(f), "red", "one", &paths, FOLDERS_WAIT)
        } else {
            make_zone_folder_waiting(&s, folder_log!(f), "red", &paths, Some(&f.head), FOLDERS_WAIT)
        };
        assert!(matches!(result, Err(FolderError::Plan(plan)) if plan.reason == "sparse path \"a*\" is a git pattern"), "request={request}");
        assert!(f.files.entry(&path).unwrap().is_none(), "request={request}");
        assert_eq!(f.git.read_ref("refs/heads/zone/red").unwrap(), if request { Some(f.head.clone()) } else { None }, "request={request}");
        assert_eq!(f.git.read_ref("refs/heads/req/red/one").unwrap(), None, "request={request}");
        assert_eq!(f.git.worktree_list().unwrap().len(), 1, "request={request}");
        assert_eq!(read_folder_record(&*f.files, &f.git.git_dir(&f.top).unwrap()).unwrap(), None, "request={request}");
        assert!(records(&f).is_empty(), "request={request}");
        assert_unlocked(&f);
    }
}

#[test]
fn missing_zone_without_start_refuses_both_make_variants_without_branches_or_worktrees() {
    let f = Fixture::new();
    let path = f.top.join("not-made");
    let s = setup(&f, &path);
    let first = make_zone_folder_waiting(&s, folder_log!(f), "absent", &["kit/zone".into()], None, FOLDERS_WAIT).unwrap_err();
    let second = make_request_folder_waiting(&s, folder_log!(f), "absent", "one", &["kit/zone".into()], FOLDERS_WAIT).unwrap_err();
    for error in [first, second] {
        assert!(error.to_string().contains("zone/absent"));
        assert!(matches!(error, FolderError::ZoneBranchMissing { branch } if branch == "zone/absent"));
    }
    assert!(f.files.entry(&path).unwrap().is_none());
    assert_eq!(f.git.read_ref("refs/heads/zone/absent").unwrap(), None);
    assert_eq!(f.git.read_ref("refs/heads/req/absent/one").unwrap(), None);
    assert!(records(&f).is_empty());
    assert_eq!(f.git.worktree_list().unwrap().len(), 1);
    assert_unlocked(&f);
}
