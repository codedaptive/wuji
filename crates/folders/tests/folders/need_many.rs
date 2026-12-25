// codechi:test zit
use crate::support::{folder_log, set_ref, setup, Fixture};
use crate::FOLDERS_WAIT;
use folders::make::read_folder_record;
use folders::record::record_path;
use folders::{make_request_folder_waiting, need_records, need_waiting};
use wuji_types::{FolderError, GitError};
use std::path::PathBuf;
use wuji_api::{FileSystem, GitFolder, GitRepo};

fn folder() -> (Fixture, PathBuf) {
    let f = Fixture::new();
    set_ref(f.git, "refs/heads/zone/red", None, &f.head);
    let path = f.top.join("folder");
    make_request_folder_waiting(&setup(&f, &path), folder_log!(f), "red", "one", &["kit/zone".into()], FOLDERS_WAIT).unwrap();
    (f, path)
}

#[test]
fn several_paths_record_each_widening_and_return_input_order() {
    let (f, path) = folder();
    let result = need_waiting(f.git, folder_log!(f), &*f.files, &path, &["other".into(), "needed/".into(), "kit/zone".into()], "bilby", FOLDERS_WAIT).unwrap();
    assert_eq!(result.added, ["other", "needed", "kit/zone"]);
    assert_eq!(result.record.needed_paths, ["kit/zone", "needed", "other"]);
    assert_eq!(read_folder_record(&*f.files, &f.git.git_dir(&path).unwrap()).unwrap(), Some(result.record));
    assert_eq!(f.git.sparse_list(&path).unwrap(), ["kit/zone", "needed", "other"].map(PathBuf::from));
    let bytes = f.files.read(&f.common.join("wuji/needs.jsonl")).unwrap().unwrap();
    assert_eq!(bytes.iter().filter(|&&b| b == b'\n').count(), 3);
    let log = need_records(f.git, &*f.files).unwrap();
    assert_eq!(log.unreadable, 0);
    assert_eq!(log.records.len(), 3);
    for (name, gap) in [("other", true), ("needed", true), ("kit/zone", false)] {
        let matches: Vec<_> = log.records.iter().filter(|r| r.path == name).collect();
        assert_eq!(matches.len(), 1, "{name}");
        assert_eq!(matches[0].gap, gap, "{name}");
        assert_eq!(matches[0].zone, "red");
        assert_eq!(matches[0].request.as_deref(), Some("one"));
        assert_eq!(matches[0].actor, "bilby");
    }
}

#[test]
fn duplicate_cleaned_paths_are_added_and_logged_once() {
    let (f, path) = folder();
    let result = need_waiting(f.git, folder_log!(f), &*f.files, &path, &["needed".into(), "needed/".into()], "bilby", FOLDERS_WAIT).unwrap();
    assert_eq!(result.added, ["needed"]);
    assert_eq!(result.record.needed_paths, ["needed"]);
    assert_eq!(f.git.sparse_list(&path).unwrap(), ["kit/zone", "needed"].map(PathBuf::from));
    let bytes = f.files.read(&f.common.join("wuji/needs.jsonl")).unwrap().unwrap();
    assert_eq!(bytes.iter().filter(|&&b| b == b'\n').count(), 1);
    let log = need_records(f.git, &*f.files).unwrap();
    assert_eq!(log.unreadable, 0);
    assert_eq!(log.records.len(), 1);
    assert_eq!(log.records[0].path, "needed");
    assert!(log.records[0].gap);
}

#[test]
fn mixed_call_adds_and_logs_only_the_path_not_yet_needed() {
    let (f, path) = folder();
    need_waiting(f.git, folder_log!(f), &*f.files, &path, &["needed".into()], "bilby", FOLDERS_WAIT).unwrap();
    let result = need_waiting(f.git, folder_log!(f), &*f.files, &path, &["needed".into(), "other".into()], "bilby", FOLDERS_WAIT).unwrap();
    assert_eq!(result.added, ["other"]);
    assert_eq!(result.record.needed_paths, ["needed", "other"]);
    let log = need_records(f.git, &*f.files).unwrap();
    assert_eq!(log.records.iter().map(|r| r.path.as_str()).collect::<Vec<_>>(), ["needed", "other"]);
}

#[test]
fn a_batch_is_checked_out_by_one_sparse_add() {
    let (f, path) = folder();
    f.git.fail_once_after("sparse_add", 1, GitError::refusal(vec!["sparse_add".into()], "second call"));
    need_waiting(f.git, folder_log!(f), &*f.files, &path, &["other".into(), "needed".into(), "kit/dependency".into()], "bilby", FOLDERS_WAIT).unwrap();
    assert_eq!(f.git.sparse_list(&path).unwrap(), ["kit/dependency", "kit/zone", "needed", "other"].map(PathBuf::from));
    let next = need_waiting(f.git, folder_log!(f), &*f.files, &path, &["kit/zone".into()], "bilby", FOLDERS_WAIT);
    assert!(matches!(next, Err(FolderError::Git(_))), "the batch made no sparse_add, or the fault was not armed: {next:?}");
}

macro_rules! refusal_case {
    ($name:ident, $paths:expr, $refused:expr) => {
        #[test]
        fn $name() {
            let (f, path) = folder();
            need_waiting(f.git, folder_log!(f), &*f.files, &path, &["kit/zone".into()], "bilby", FOLDERS_WAIT).unwrap();
            let record = record_path(&f.git.git_dir(&path).unwrap());
            let log = f.common.join("wuji/needs.jsonl");
            let before_record = f.files.read(&record).unwrap().unwrap();
            let before_log = f.files.read(&log).unwrap().unwrap();
            let before_sparse = f.git.sparse_list(&path).unwrap();
            let paths: Vec<String> = $paths.iter().map(|p: &&str| (*p).into()).collect();
            match need_waiting(f.git, folder_log!(f), &*f.files, &path, &paths, "bilby", FOLDERS_WAIT) {
                Err(FolderError::Plan(error)) => {
                    if let Some(refused) = $refused {
                        assert!(error.reason.contains(refused), "{}", error.reason);
                    }
                }
                _ => panic!("expected Plan refusal"),
            }
            assert_eq!(f.files.read(&record).unwrap().unwrap(), before_record);
            assert_eq!(f.files.read(&log).unwrap().unwrap(), before_log);
            assert_eq!(f.git.sparse_list(&path).unwrap(), before_sparse);
        }
    };
}

refusal_case!(refuses_parent_path_without_writes, ["needed", "../x"], Some("../x"));
refusal_case!(refuses_dot_without_writes, ["needed", "."], Some("\".\""));
refusal_case!(refuses_empty_list_without_writes, [] as [&str; 0], None::<&str>);

#[test]
fn repeat_mends_interrupted_multi_path_sparse_add() {
    let (f, path) = folder();
    f.git.fail_once("sparse_add", GitError::refusal(vec!["sparse_add".into()], "interrupted"));
    let result = need_waiting(f.git, folder_log!(f), &*f.files, &path, &["other".into(), "needed".into()], "bilby", FOLDERS_WAIT);
    assert!(matches!(result, Err(FolderError::Git(_))), "{result:?}");
    assert_eq!(f.git.sparse_list(&path).unwrap(), [PathBuf::from("kit/zone")]);
    let git_dir = f.git.git_dir(&path).unwrap();
    assert_eq!(read_folder_record(&*f.files, &git_dir).unwrap().unwrap().needed_paths, ["needed", "other"]);
    let bytes = f.files.read(&record_path(&git_dir)).unwrap().unwrap();
    let log = f.files.read(&f.common.join("wuji/needs.jsonl")).unwrap().unwrap();
    let result = need_waiting(f.git, folder_log!(f), &*f.files, &path, &["other".into(), "needed".into()], "bilby", FOLDERS_WAIT).unwrap();
    assert!(result.added.is_empty());
    assert_eq!(result.record.needed_paths, ["needed", "other"]);
    assert_eq!(f.git.sparse_list(&path).unwrap(), ["kit/zone", "needed", "other"].map(PathBuf::from));
    assert_eq!(f.files.read(&record_path(&git_dir)).unwrap().unwrap(), bytes);
    assert_eq!(f.files.read(&f.common.join("wuji/needs.jsonl")).unwrap().unwrap(), log);
}
