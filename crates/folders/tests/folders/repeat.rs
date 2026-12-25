// codechi:test zit
use super::maintenance_support::records;
use crate::support::{assert_ordinary, folder_log, set_ref, setup, write, Fixture};
use crate::FOLDERS_WAIT;
use folders::make::read_folder_record;
use folders::record::record_path;
use folders::{make_request_folder_waiting, make_zone_folder_waiting};
use wuji_types::{FolderError, GitError, IndexTreeError, LockName};
use std::path::PathBuf;
use std::time::Duration;
use wuji_api::{FileSystem, GitFolder, GitRefs, GitRepo, LogOps};

#[test]
fn repeats_finish_real_interrupted_zone_and_request_fill_without_new_branch_ops() {
    for request in [false, true] {
        let f = Fixture::new();
        if request { set_ref(f.git, "refs/heads/zone/red", None, &f.head); }
        let path = f.top.join("folder");
        let s = setup(&f, &path);
        let paths = ["kit/zone".into()];
        let make = |base| if request {
            make_request_folder_waiting(&s, folder_log!(f), "red", "one", &paths, FOLDERS_WAIT)
        } else {
            make_zone_folder_waiting(&s, folder_log!(f), "red", &paths, base, FOLDERS_WAIT)
        };
        f.git.fail_once("sparse_set", GitError::refusal(vec![], "interrupted fill"));
        assert!(matches!(make(Some(&f.head)), Err(FolderError::Git(_))));
        let git_dir = f.git.git_dir(&path).unwrap();
        let before_record = read_folder_record(&*f.files, &git_dir).unwrap().unwrap();
        let record_bytes = f.files.read(&record_path(&git_dir)).unwrap().unwrap();
        assert!(f.files.entry(&path.join("kit/zone/file")).unwrap().is_none());
        let before_log = records(&f);
        assert_eq!(before_log.len(), 2);
        f.files.fail_once(system_memory::Method::FreeBytes, std::io::Error::other("probe unavailable"));
        let record = make(Some(&f.head)).unwrap();
        assert_eq!(f.files.free_bytes(&path).unwrap_err().to_string(), "probe unavailable", "request={request}");
        assert_eq!(record, before_record);
        assert_eq!(f.files.read(&record_path(&git_dir)).unwrap().unwrap(), record_bytes);
        assert_eq!(records(&f), before_log);
        assert_eq!(f.git.worktree_list().unwrap().len(), 2);
        assert_ordinary(&f, &path, if request { "req/red/one" } else { "zone/red" }, &f.head, &["kit/zone"]);
        assert_eq!(f.files.read(&path.join("kit/zone/file")).unwrap().unwrap(), b"zone\n");
        write(&f, &path, "kit/zone/file", b"unsaved work\n");
        write(&f, &path, "kit/zone/untracked", b"untracked work\n");
        assert_eq!(make(None).unwrap(), record);
        assert_eq!(f.files.read(&path.join("kit/zone/file")).unwrap().unwrap(), b"unsaved work\n");
        assert_eq!(f.files.read(&path.join("kit/zone/untracked")).unwrap().unwrap(), b"untracked work\n");
        assert_eq!(records(&f), before_log);
    }
}

#[test]
fn different_record_refuses_naming_existing_folder_without_replacing_record_or_work() {
    for request in [false, true] {
        let f = Fixture::new();
        if request { set_ref(f.git, "refs/heads/zone/red", None, &f.head); }
        let path = f.top.join("folder");
        let s = setup(&f, &path);
        let record = if request { make_request_folder_waiting(&s, folder_log!(f), "red", "one", &["kit/zone".into()], FOLDERS_WAIT).unwrap() }
            else { make_zone_folder_waiting(&s, folder_log!(f), "red", &["kit/zone".into()], Some(&f.head), FOLDERS_WAIT).unwrap() };
        write(&f, &path, "kit/zone/file", b"do not replace\n");
        let git_dir = f.git.git_dir(&path).unwrap();
        let before_record = f.files.read(&record_path(&git_dir)).unwrap().unwrap();
        let before_log = records(&f);
        let result = if request { make_request_folder_waiting(&s, folder_log!(f), "red", "two", &["kit/zone".into()], FOLDERS_WAIT) }
            else { make_zone_folder_waiting(&s, folder_log!(f), "red", &["needed".into()], Some(&f.head), FOLDERS_WAIT) };
        let error = result.unwrap_err();
        let text = error.to_string();
        assert!(text.contains(&path.display().to_string()) && text.contains("red"), "{text}");
        if request { assert!(text.contains("one"), "{text}"); }
        match error {
            FolderError::DifferentFolder { path: actual, existing } => { assert_eq!(actual, path); assert_eq!(existing, record); }
            other => panic!("expected DifferentFolder: {other:?}"),
        }
        assert_eq!(f.files.read(&record_path(&git_dir)).unwrap().unwrap(), before_record);
        assert_eq!(records(&f), before_log);
        assert_eq!(f.files.read(&path.join("kit/zone/file")).unwrap().unwrap(), b"do not replace\n");
        assert_eq!(f.git.read_ref("refs/heads/req/red/two").unwrap(), None);
        assert_eq!(f.git.worktree_list().unwrap().len(), 2);
    }
}

#[test]
fn same_record_repeat_during_conflicted_rebase_preserves_unmerged_index_and_work() {
    let f = Fixture::new();
    set_ref(f.git, "refs/heads/zone/red", None, &f.head);
    let path = f.top.join("folder");
    let s = setup(&f, &path);
    let record = make_request_folder_waiting(&s, folder_log!(f), "red", "one", &["kit/zone".into()], FOLDERS_WAIT).unwrap();
    write(&f, &path, "kit/zone/conflict", b"request side\n");
    f.git.mark_unmerged(&path, &["kit/zone/conflict"]).unwrap();
    let git_dir = f.git.git_dir(&path).unwrap();
    let rebase = [
        ("rebase-merge/head-name", "refs/heads/req/red/one\n"),
        ("rebase-merge/onto", "1f7a7a472abf3dd9643fd615f6da379c4acb3e3a\n"),
        ("rebase-merge/orig-head", "9c3e5b0d27a14f68b1d2c7e80f4a6935d8e1b7c2\n"),
    ];
    for (name, bytes) in rebase {
        f.files.write_whole(&git_dir.join(name), bytes.as_bytes()).unwrap();
    }
    let unmerged = Err(IndexTreeError::Unmerged { paths: vec!["kit/zone/conflict".into()] });
    let status = f.git.status_paths(&path).unwrap();
    assert_eq!(status.conflicted, [PathBuf::from("kit/zone/conflict")]);
    assert_eq!(f.git.index_tree(&path), unmerged);
    let conflict_before = f.files.read(&path.join("kit/zone/conflict")).unwrap().unwrap();
    assert_eq!(conflict_before, b"request side\n");
    let log_before = records(&f);
    let result = make_request_folder_waiting(&s, folder_log!(f), "red", "one", &["kit/zone".into()], FOLDERS_WAIT);
    assert_eq!(f.git.status_paths(&path).unwrap(), status);
    assert_eq!(f.git.index_tree(&path), unmerged);
    assert_eq!(f.files.read(&path.join("kit/zone/conflict")).unwrap().unwrap(), conflict_before);
    for (name, bytes) in rebase {
        assert_eq!(f.files.read(&git_dir.join(name)).unwrap().unwrap(), bytes.as_bytes(), "{name}");
    }
    assert_eq!(read_folder_record(&*f.files, &git_dir).unwrap(), Some(record.clone()));
    assert_eq!(records(&f), log_before);
    f.log.with_lock_waiting(&LockName::Folders, "check-release", Duration::ZERO, || Ok::<_, ()>(())).unwrap();
    assert_eq!(result.unwrap(), record, "same record is returned without refusal");
}
