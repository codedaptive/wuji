// codechi:test zit
use crate::maintenance_support::records;
use crate::support::{folder_log, set_ref, setup, Fixture};
use folders::{make_request_folder_waiting, make_zone_folder_waiting, need_waiting, need_records, sweep_build};
use wuji_types::{FolderError, GitError, LockError, LockName, LockRecord, LockWait, NeedRecord, gaps};
use crate::FOLDERS_WAIT;
use folders::make::read_folder_record;
use folders::record::record_path;
use std::{cell::RefCell, path::PathBuf, time::Duration};
use system_memory::Method;
use wuji_api::{FileSystem, GitFolder, GitRepo};

#[test]
fn need_widens_cone_and_record_repeat_is_inert_and_repeated_make_keeps_needed_paths() {
    let f = Fixture::new();
    set_ref(f.git, "refs/heads/zone/red", None, &f.head);
    let path = f.top.join("folder");
    let s = setup(&f, &path);
    let made = make_request_folder_waiting(&s, folder_log!(f), "red", "one", &["kit/zone".into()], FOLDERS_WAIT).unwrap();
    assert_eq!(f.git.sparse_list(&path).unwrap(), [PathBuf::from("kit/zone")]);
    assert!(gaps(&made).is_empty());
    let log_before = records(&f);
    let covered = need_waiting(f.git, folder_log!(f), &*f.files, &path, &["kit/zone".into()], "test-actor", FOLDERS_WAIT).unwrap().record;
    assert_eq!(covered.needed_paths, ["kit/zone"]);
    assert!(gaps(&covered).is_empty());
    let record = need_waiting(f.git, folder_log!(f), &*f.files, &path, &["needed/".into()], "test-actor", FOLDERS_WAIT).unwrap().record;
    let mut expected = made;
    expected.needed_paths = vec!["kit/zone".into(), "needed".into()];
    assert_eq!(record, expected);
    assert_eq!(gaps(&record), ["needed"]);
    assert_eq!(f.git.sparse_list(&path).unwrap(), ["kit/zone", "needed"].map(PathBuf::from));
    let git_dir = f.git.git_dir(&path).unwrap();
    assert_eq!(read_folder_record(&*f.files, &git_dir).unwrap(), Some(record.clone()));
    let record_before = f.files.read(&record_path(&git_dir)).unwrap().unwrap();
    assert_eq!(need_waiting(f.git, folder_log!(f), &*f.files, &path, &["needed".into()], "test-actor", FOLDERS_WAIT).unwrap().record, record);
    assert_eq!(f.files.read(&record_path(&git_dir)).unwrap().unwrap(), record_before);
    assert_eq!(f.git.sparse_list(&path).unwrap(), ["kit/zone", "needed"].map(PathBuf::from));
    assert_eq!(make_request_folder_waiting(&s, folder_log!(f), "red", "one", &["kit/zone".into()], FOLDERS_WAIT).unwrap(), record);
    assert_eq!(f.git.sparse_list(&path).unwrap(), ["kit/zone", "needed"].map(PathBuf::from));
    assert_eq!(f.files.read(&record_path(&git_dir)).unwrap().unwrap(), record_before);
    assert_eq!(records(&f), log_before);
}

#[test]
fn repeated_need_finishes_interruption_after_record_write_before_sparse_add() {
    let f = Fixture::new();
    set_ref(f.git, "refs/heads/zone/red", None, &f.head);
    let path = f.top.join("folder");
    make_request_folder_waiting(&setup(&f, &path), folder_log!(f), "red", "one", &["kit/zone".into()], FOLDERS_WAIT).unwrap();
    f.git.fail_once("sparse_add", GitError::refusal(vec!["sparse_add".into()], "interrupted"));
    let result = need_waiting(f.git, folder_log!(f), &*f.files, &path, &["needed".into()], "test-actor", FOLDERS_WAIT);
    assert!(matches!(result, Err(FolderError::Git(_))), "{result:?}");
    assert_eq!(f.git.sparse_list(&path).unwrap(), [PathBuf::from("kit/zone")]);
    let git_dir = f.git.git_dir(&path).unwrap();
    let record = read_folder_record(&*f.files, &git_dir).unwrap().unwrap();
    assert_eq!(record.needed_paths, ["needed"]);
    let bytes = f.files.read(&record_path(&git_dir)).unwrap().unwrap();
    let log_before = records(&f);
    assert_eq!(need_waiting(f.git, folder_log!(f), &*f.files, &path, &["needed".into()], "test-actor", FOLDERS_WAIT).unwrap().record, record);
    assert_eq!(f.git.sparse_list(&path).unwrap(), ["kit/zone", "needed"].map(PathBuf::from));
    assert_eq!(f.files.read(&record_path(&git_dir)).unwrap().unwrap(), bytes);
    assert_eq!(records(&f), log_before);
    assert!(f.files.entry(&git_dir.join("wuji-folder.json.tmp")).unwrap().is_none());
}

#[test]
fn need_refuses_plain_worktree_and_invalid_path_without_adopting_or_changing_record() {
    let f = Fixture::new();
    let plain = f.top.join("plain");
    f.git.worktree_add(&plain, &f.head, None).unwrap();
    let error = need_waiting(f.git, folder_log!(f), &*f.files, &plain, &["needed".into()], "test-actor", FOLDERS_WAIT).unwrap_err();
    assert!(matches!(error, FolderError::NotAFolder { path, .. } if path == plain));
    assert!(f.files.entry(&record_path(&f.git.git_dir(&plain).unwrap())).unwrap().is_none());
    assert!(records(&f).is_empty());
    set_ref(f.git, "refs/heads/zone/red", None, &f.head);
    let path = f.top.join("folder");
    make_request_folder_waiting(&setup(&f, &path), folder_log!(f), "red", "one", &["kit/zone".into()], FOLDERS_WAIT).unwrap();
    let record_file = record_path(&f.git.git_dir(&path).unwrap());
    let before_record = f.files.read(&record_file).unwrap().unwrap();
    let before_log = records(&f);
    assert!(matches!(need_waiting(f.git, folder_log!(f), &*f.files, &path, &["../outside".into()], "test-actor", FOLDERS_WAIT), Err(FolderError::Plan(_))));
    assert_eq!(f.files.read(&record_file).unwrap().unwrap(), before_record);
    assert_eq!(records(&f), before_log);
}

#[test]
fn need_logs_widenings_and_repeats() {
    for (zone_folder, given, clean, gap) in [
        (false, "needed/", "needed", true),
        (false, "kit/zone", "kit/zone", false),
        (false, "Cargo.toml", "Cargo.toml", true),
        (true, "needed", "needed", true),
    ] {
        let f = Fixture::new();
        let path = f.top.join("folder");
        let s = setup(&f, &path);
        if zone_folder {
            make_zone_folder_waiting(&s, folder_log!(f), "red", &["kit/zone".into()], Some(&f.head), FOLDERS_WAIT).unwrap();
        } else {
            set_ref(f.git, "refs/heads/zone/red", None, &f.head);
            make_request_folder_waiting(&s, folder_log!(f), "red", "one", &["kit/zone".into()], FOLDERS_WAIT).unwrap();
        }
        f.log.set_unix_now(1234);
        need_waiting(f.git, folder_log!(f), &*f.files, &path, &[given.to_string()], "bilby", FOLDERS_WAIT).unwrap();
        let file = f.common.join("wuji").join("needs.jsonl");
        let bytes = f.files.read(&file).unwrap().unwrap();
        assert_eq!(bytes.iter().filter(|&&b| b == b'\n').count(), 1, "{given}");
        let log = need_records(f.git, &*f.files).unwrap();
        assert_eq!(log.unreadable, 0, "{given}");
        assert_eq!(log.records.len(), 1, "{given}");
        let record = &log.records[0];
        assert_eq!(record.zone, "red");
        assert_eq!(record.request.as_deref(), if zone_folder { None } else { Some("one") });
        assert_eq!(record.path, clean);
        assert_eq!(record.gap, gap);
        assert_eq!(record.actor, "bilby");
        assert_eq!(record.time, 1234);
        need_waiting(f.git, folder_log!(f), &*f.files, &path, &[clean.to_string()], "another", FOLDERS_WAIT).unwrap();
        assert_eq!(f.files.read(&file).unwrap().unwrap(), bytes, "repeat {given}");
        sweep_build(f.git, &*f.files, 1234, 0).unwrap();
        assert_eq!(f.files.read(&file).unwrap().unwrap(), bytes, "sweep {given}");
    }
}

#[test]
fn need_repairs_record_written_before_log_line() {
    for garbage in [false, true] {
        let f = Fixture::new();
        set_ref(f.git, "refs/heads/zone/red", None, &f.head);
        let path = f.top.join("folder");
        make_request_folder_waiting(&setup(&f, &path), folder_log!(f), "red", "one", &["kit/zone".into()], FOLDERS_WAIT).unwrap();
        let record = record_path(&f.git.git_dir(&path).unwrap());
        let text = String::from_utf8(f.files.read(&record).unwrap().unwrap()).unwrap();
        assert!(text.contains("\"needed_paths\":[]"));
        f.files.write_whole(&record, text.replace("\"needed_paths\":[]", "\"needed_paths\":[\"needed\"]").as_bytes()).unwrap();
        let file = f.common.join("wuji").join("needs.jsonl");
        if garbage {
            f.files.write_whole(&file, b"garbage\n").unwrap();
        }
        need_waiting(f.git, folder_log!(f), &*f.files, &path, &["needed".into()], "bilby", FOLDERS_WAIT).unwrap();
        let log = need_records(f.git, &*f.files).unwrap();
        assert_eq!(log.unreadable, usize::from(garbage));
        assert_eq!(log.records.len(), 1);
        assert_eq!(log.records[0].zone, "red");
        assert_eq!(log.records[0].request.as_deref(), Some("one"));
        assert_eq!(log.records[0].path, "needed");
        let bytes = f.files.read(&file).unwrap().unwrap();
        assert_eq!(bytes.iter().filter(|&&b| b == b'\n').count(), if garbage { 2 } else { 1 });
        need_waiting(f.git, folder_log!(f), &*f.files, &path, &["needed".into()], "bilby", FOLDERS_WAIT).unwrap();
        assert_eq!(f.files.read(&file).unwrap().unwrap(), bytes);
    }
}

#[test]
fn need_records_reads_missing_and_corrupt_log() {
    let f = Fixture::new();
    let empty = need_records(f.git, &*f.files).unwrap();
    assert!(empty.records.is_empty());
    assert_eq!(empty.unreadable, 0);
    set_ref(f.git, "refs/heads/zone/red", None, &f.head);
    let path = f.top.join("folder");
    make_request_folder_waiting(&setup(&f, &path), folder_log!(f), "red", "one", &["kit/zone".into()], FOLDERS_WAIT).unwrap();
    need_waiting(f.git, folder_log!(f), &*f.files, &path, &["needed".into()], "bilby", FOLDERS_WAIT).unwrap();
    let file = f.common.join("wuji").join("needs.jsonl");
    f.files.append_line(&file, b"garbage").unwrap();
    need_waiting(f.git, folder_log!(f), &*f.files, &path, &["other".into()], "bilby", FOLDERS_WAIT).unwrap();
    let log = need_records(f.git, &*f.files).unwrap();
    assert_eq!(log.unreadable, 1);
    assert_eq!(log.records.iter().map(|r| r.path.as_str()).collect::<Vec<_>>(), ["needed", "other"]);
    let mut bytes = f.files.read(&file).unwrap().unwrap();
    bytes.extend_from_slice(b"{\"time\":1,\"zone\":\"red\",\"request\":\"one\",\"path\":\"caf\xc3");
    f.files.write_whole(&file, &bytes).unwrap();
    let torn = need_records(f.git, &*f.files).unwrap();
    assert_eq!(torn.unreadable, 2);
    assert_eq!(torn.records, log.records);
}

#[test]
fn need_appends_a_line_unless_a_mending_repeat_finds_its_own() {
    for (name, killed, zone, request, logged, appended) in [
        ("a repeat's own line", true, "red", Some("one"), "needed", false),
        ("another zone's line", true, "blue", Some("one"), "needed", true),
        ("another request's line", true, "red", Some("two"), "needed", true),
        ("the zone folder's line", true, "red", None, "needed", true),
        ("another path's line", true, "red", Some("one"), "other", true),
        ("a new need after an earlier request of that name", false, "red", Some("one"), "needed", true),
    ] {
        let f = Fixture::new();
        set_ref(f.git, "refs/heads/zone/red", None, &f.head);
        let path = f.top.join("folder");
        make_request_folder_waiting(&setup(&f, &path), folder_log!(f), "red", "one", &["kit/zone".into()], FOLDERS_WAIT).unwrap();
        let need = || need_waiting(f.git, folder_log!(f), &*f.files, &path, &["needed".into()], "bilby", FOLDERS_WAIT);
        if killed {
            f.files.fail_once(Method::AppendLine, std::io::Error::other("killed before the line"));
            assert!(need().is_err(), "{name}");
        }
        let request_json = request.map_or("null".to_string(), |r| format!("\"{r}\""));
        let line = format!(
            r#"{{"time":7,"zone":"{zone}","request":{request_json},"path":"{logged}","gap":true,"actor":"simms"}}"#
        );
        f.files.write_whole(&f.common.join("wuji/needs.jsonl"), format!("{line}\n").as_bytes()).unwrap();
        f.log.set_unix_now(1234);

        let added = need().unwrap().added;
        assert_eq!(added.is_empty(), killed, "{name}: {added:?}");
        let mut expected = vec![NeedRecord {
            time: 7, zone: zone.into(), request: request.map(str::to_owned), path: logged.into(), gap: true, actor: "simms".into(),
        }];
        if appended {
            expected.push(NeedRecord {
                time: 1234, zone: "red".into(), request: Some("one".into()), path: "needed".into(), gap: true, actor: "bilby".into(),
            });
        }
        let log = need_records(f.git, &*f.files).unwrap();
        assert_eq!(log.records, expected, "{name}");
        assert_eq!(log.unreadable, 0, "{name}");
    }
}

#[test]
fn need_takes_a_path_the_commit_does_not_hold() {
    let f = Fixture::new();
    set_ref(f.git, "refs/heads/zone/red", None, &f.head);
    let path = f.top.join("folder");
    make_request_folder_waiting(&setup(&f, &path), folder_log!(f), "red", "one", &["kit/zone".into()], FOLDERS_WAIT).unwrap();
    let result = need_waiting(f.git, folder_log!(f), &*f.files, &path, &["absent/dir/".into()], "bilby", FOLDERS_WAIT).unwrap();
    assert_eq!(result.added, ["absent/dir"]);
    assert_eq!(result.record.needed_paths, ["absent/dir"]);
    assert_eq!(f.git.sparse_list(&path).unwrap(), ["absent/dir", "kit/zone"].map(PathBuf::from));
    let log = need_records(f.git, &*f.files).unwrap();
    assert_eq!(log.records.iter().map(|r| r.path.as_str()).collect::<Vec<_>>(), ["absent/dir"]);
}

#[test]
fn need_past_the_folders_wait_bound_is_refused_before_anything_is_written() {
    let f = Fixture::new();
    set_ref(f.git, "refs/heads/zone/red", None, &f.head);
    let path = f.top.join("folder");
    make_request_folder_waiting(&setup(&f, &path), folder_log!(f), "red", "one", &["kit/zone".into()], FOLDERS_WAIT).unwrap();
    let record = record_path(&f.git.git_dir(&path).unwrap());
    let record_before = f.files.read(&record).unwrap().unwrap();
    let log_before = records(&f);
    let holder = LockRecord { start: None, pid: 42, host: "other-host".into(), key: "other-command".into(), since: 123 };
    f.log.hold_lock(&LockName::Folders, holder.clone());
    let notices = RefCell::new(Vec::new());
    let wait = LockWait {
        bound: Duration::from_millis(200),
        notify: &|name, held| notices.borrow_mut().push((name.clone(), held.clone())),
    };
    match need_waiting(f.git, folder_log!(f), &*f.files, &path, &["needed".into()], "bilby", wait) {
        Err(FolderError::Lock(LockError::Held { holder: actual, .. })) => assert_eq!(actual, holder),
        other => panic!("expected held folders lock: {other:?}"),
    }
    assert_eq!(notices.into_inner(), vec![(LockName::Folders, holder)]);
    assert_eq!(f.files.read(&record).unwrap().unwrap(), record_before);
    assert!(f.files.entry(&f.common.join("wuji/needs.jsonl")).unwrap().is_none());
    assert_eq!(f.git.sparse_list(&path).unwrap(), [PathBuf::from("kit/zone")]);
    assert!(f.files.entry(&path.join("needed")).unwrap().is_none());
    assert_eq!(records(&f), log_before);
}

#[test]
fn need_on_a_nested_file_adds_its_parent_folder_to_the_cone_and_keeps_the_file_in_the_record() {
    let f = Fixture::new();
    set_ref(f.git, "refs/heads/zone/red", None, &f.head);
    let path = f.top.join("folder");
    let s = setup(&f, &path);
    make_request_folder_waiting(&s, folder_log!(f), "red", "one", &["kit/zone".into()], FOLDERS_WAIT).unwrap();

    let record = need_waiting(f.git, folder_log!(f), &*f.files, &path, &["needed/file".into()], "test-actor", FOLDERS_WAIT).unwrap().record;
    assert_eq!(record.needed_paths, ["needed/file"]);
    assert_eq!(f.files.read(&path.join("needed/file")).unwrap().unwrap(), b"needed\n");
    assert_eq!(f.git.sparse_list(&path).unwrap(), ["kit/zone", "needed"].map(PathBuf::from));
    let log = need_records(f.git, &*f.files).unwrap();
    assert_eq!(log.records.len(), 1);
    assert_eq!(log.records[0].path, "needed/file");

    let record = need_waiting(f.git, folder_log!(f), &*f.files, &path, &["kit/zone/file".into()], "test-actor", FOLDERS_WAIT).unwrap().record;
    assert_eq!(f.git.sparse_list(&path).unwrap(), ["kit/zone", "needed"].map(PathBuf::from));
    assert_eq!(make_request_folder_waiting(&s, folder_log!(f), "red", "one", &["kit/zone".into()], FOLDERS_WAIT).unwrap(), record);
    assert_eq!(f.git.sparse_list(&path).unwrap(), ["kit/zone", "needed"].map(PathBuf::from));
    assert_eq!(f.files.read(&path.join("needed/file")).unwrap().unwrap(), b"needed\n");
}
