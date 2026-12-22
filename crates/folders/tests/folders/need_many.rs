// codechi:test rit
use crate::support::{run, setup, Fixture};
use crate::FOLDERS_WAIT;
use folders::make::read_folder_record;
use folders::record::record_path;
use folders::{make_request_folder_waiting, need_records, need_waiting, FolderError};
use gitio::Git;
use oplog::KillPidProbe;
use std::fs;
use std::path::PathBuf;

fn folder() -> (Fixture, PathBuf) {
    let f = Fixture::new();
    run(&f.git, &["update-ref", "refs/heads/zone/red", f.head.as_str()]);
    let path = f.repo.path.join("folder");
    make_request_folder_waiting(&setup(&f.git, &path), "red", "one", &["kit/zone".into()], FOLDERS_WAIT).unwrap();
    (f, path)
}

#[test]
fn several_paths_record_each_widening_and_return_input_order() {
    let (f, path) = folder();
    let result = need_waiting(&f.git, &path, &["other".into(), "needed/".into(), "kit/zone".into()], "bilby", &KillPidProbe, FOLDERS_WAIT).unwrap();
    assert_eq!(result.added, ["other", "needed", "kit/zone"]);
    assert_eq!(result.record.needed_paths, ["kit/zone", "needed", "other"]);
    assert_eq!(read_folder_record(&f.git.git_dir(&path).unwrap()).unwrap(), Some(result.record));
    assert_eq!(run(&Git::new(&path), &["sparse-checkout", "list"]), b"kit/zone\nneeded\nother\n");
    let bytes = fs::read(f.common.join("wuji/needs.jsonl")).unwrap();
    assert_eq!(bytes.iter().filter(|&&b| b == b'\n').count(), 3);
    let log = need_records(&f.git).unwrap();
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
    let result = need_waiting(&f.git, &path, &["needed".into(), "needed/".into()], "bilby", &KillPidProbe, FOLDERS_WAIT).unwrap();
    assert_eq!(result.added, ["needed"]);
    assert_eq!(result.record.needed_paths, ["needed"]);
    assert_eq!(run(&Git::new(&path), &["sparse-checkout", "list"]), b"kit/zone\nneeded\n");
    let bytes = fs::read(f.common.join("wuji/needs.jsonl")).unwrap();
    assert_eq!(bytes.iter().filter(|&&b| b == b'\n').count(), 1);
    let log = need_records(&f.git).unwrap();
    assert_eq!(log.unreadable, 0);
    assert_eq!(log.records.len(), 1);
    assert_eq!(log.records[0].path, "needed");
    assert!(log.records[0].gap);
}

#[test]
fn mixed_call_adds_and_logs_only_the_path_not_yet_needed() {
    let (f, path) = folder();
    need_waiting(&f.git, &path, &["needed".into()], "bilby", &KillPidProbe, FOLDERS_WAIT).unwrap();
    let result = need_waiting(&f.git, &path, &["needed".into(), "other".into()], "bilby", &KillPidProbe, FOLDERS_WAIT).unwrap();
    assert_eq!(result.added, ["other"]);
    assert_eq!(result.record.needed_paths, ["needed", "other"]);
    let log = need_records(&f.git).unwrap();
    assert_eq!(log.records.iter().map(|r| r.path.as_str()).collect::<Vec<_>>(), ["needed", "other"]);
}

macro_rules! refusal_case {
    ($name:ident, $paths:expr, $refused:expr) => {
        #[test]
        fn $name() {
            let (f, path) = folder();
            need_waiting(&f.git, &path, &["kit/zone".into()], "bilby", &KillPidProbe, FOLDERS_WAIT).unwrap();
            let record = record_path(&f.git.git_dir(&path).unwrap());
            let log = f.common.join("wuji/needs.jsonl");
            let before_record = fs::read(&record).unwrap();
            let before_log = fs::read(&log).unwrap();
            let local = Git::new(&path);
            let before_sparse = run(&local, &["sparse-checkout", "list"]);
            let paths: Vec<String> = $paths.iter().map(|p: &&str| (*p).into()).collect();
            match need_waiting(&f.git, &path, &paths, "bilby", &KillPidProbe, FOLDERS_WAIT) {
                Err(FolderError::Plan(error)) => {
                    if let Some(refused) = $refused {
                        assert!(error.reason.contains(refused), "{}", error.reason);
                    }
                }
                _ => panic!("expected Plan refusal"),
            }
            assert_eq!(fs::read(record).unwrap(), before_record);
            assert_eq!(fs::read(log).unwrap(), before_log);
            assert_eq!(run(&local, &["sparse-checkout", "list"]), before_sparse);
        }
    };
}

refusal_case!(refuses_parent_path_without_writes, ["needed", "../x"], Some("../x"));
refusal_case!(refuses_dot_without_writes, ["needed", "."], Some("\".\""));
refusal_case!(refuses_empty_list_without_writes, [] as [&str; 0], None::<&str>);

#[cfg(unix)]
#[test]
fn repeat_mends_interrupted_multi_path_sparse_add() {
    use crate::support::{assert_child_passed, shim_child};
    let (f, path) = folder();
    let output = shim_child("need_many::interrupted_need_many_child", &f.common.join("shim-interrupt-need-many"), br#"if [ "$(git_word 1 "$@")" = sparse-checkout ] && [ "$(git_word 2 "$@")" = add ]; then exit 75; fi
exec "$real_git" "$@"
"#)
        .env("WUJI_TEST_REPO", &f.repo.path).env("WUJI_TEST_FOLDER", &path)
        .output().unwrap();
    assert_child_passed(&output);
    assert!(!path.join("needed/file").exists());
    assert!(!path.join("other/file").exists());
    let git_dir = f.git.git_dir(&path).unwrap();
    assert_eq!(read_folder_record(&git_dir).unwrap().unwrap().needed_paths, ["needed", "other"]);
    let bytes = fs::read(record_path(&git_dir)).unwrap();
    let log = fs::read(f.common.join("wuji/needs.jsonl")).unwrap();
    let result = need_waiting(&f.git, &path, &["other".into(), "needed".into()], "bilby", &KillPidProbe, FOLDERS_WAIT).unwrap();
    assert!(result.added.is_empty());
    assert_eq!(result.record.needed_paths, ["needed", "other"]);
    assert_eq!(fs::read(path.join("needed/file")).unwrap(), b"needed\n");
    assert_eq!(fs::read(path.join("other/file")).unwrap(), b"other\n");
    assert_eq!(fs::read(record_path(&git_dir)).unwrap(), bytes);
    assert_eq!(fs::read(f.common.join("wuji/needs.jsonl")).unwrap(), log);
}

#[cfg(unix)]
#[test]
#[ignore = "runs only as the shimmed child of repeat_mends_interrupted_multi_path_sparse_add"]
fn interrupted_need_many_child() {
    let path = |name| PathBuf::from(std::env::var_os(name).unwrap());
    let result = need_waiting(&Git::new(path("WUJI_TEST_REPO")), &path("WUJI_TEST_FOLDER"), &["other".into(), "needed".into()], "bilby", &KillPidProbe, FOLDERS_WAIT);
    assert!(matches!(result, Err(FolderError::Git(_))));
}
