// codechi:test rit
//! Temporary sparse-cone changes in real request, zone and attempt folders.
use super::attempt_support::Attempts;
use crate::support::{run, setup, write, Fixture};
use folders::{make_request_folder_waiting, make_zone_folder_waiting, narrow_waiting, need_waiting, widen_waiting, FolderError};
use crate::FOLDERS_WAIT;
use folders::make::read_folder_record;
use folders::record::record_path;
use gitio::Git;
use oplog::KillPidProbe;
use std::{fs, path::Path};

fn paths(given: &[&str]) -> Vec<String> { given.iter().map(|s| (*s).into()).collect() }

fn cone(path: &Path) -> Vec<String> {
    String::from_utf8(run(&Git::new(path), &["sparse-checkout", "list"]))
        .unwrap().lines().map(str::to_owned).collect()
}

#[test]
fn request_widen_and_narrow_restore_recorded_cone_and_keep_edits() {
    let f = Fixture::new();
    run(&f.git, &["update-ref", "refs/heads/zone/red", f.head.as_str()]);
    let path = f.repo.path.join("request");
    make_request_folder_waiting(&setup(&f.git, &path), "red", "one", &paths(&["kit/zone/file", "Cargo.toml"]), FOLDERS_WAIT).unwrap();
    need_waiting(&f.git, &path, &["needed/file".into()], "test-actor", &KillPidProbe, FOLDERS_WAIT).unwrap();
    let dir = f.git.git_dir(&path).unwrap();
    let record = read_folder_record(&dir).unwrap().unwrap();
    assert_eq!(record.needed_paths, ["needed/file"]);
    let log_file = f.common.join("wuji/needs.jsonl");
    let log = fs::read(&log_file).unwrap();

    let added = widen_waiting(&f.git, &path, &paths(&["other/file", "README"]), &KillPidProbe, FOLDERS_WAIT).unwrap();
    assert!(added.changed);
    assert_eq!(added.paths, paths(&["kit/zone", "needed", "other"]));
    assert_eq!(cone(&path), added.paths);
    let index = fs::read(dir.join("index")).unwrap();
    let repeated = widen_waiting(&f.git, &path, &paths(&["other/file"]), &KillPidProbe, FOLDERS_WAIT).unwrap();
    assert!(!repeated.changed);
    assert_eq!(repeated.paths, added.paths);
    assert_eq!(fs::read(dir.join("index")).unwrap(), index);

    write(&path, "other/file", b"unsaved edit\n");
    let narrowed = narrow_waiting(&f.git, &path, &paths(&["kit/dependency"]), &KillPidProbe, FOLDERS_WAIT).unwrap();
    assert!(narrowed.changed);
    assert_eq!(narrowed.paths, paths(&["kit/zone", "needed"]));
    assert_eq!(cone(&path), narrowed.paths);
    assert_eq!(fs::read(path.join("other/file")).unwrap(), b"unsaved edit\n");
    let index = fs::read(dir.join("index")).unwrap();
    let repeated = narrow_waiting(&f.git, &path, &[], &KillPidProbe, FOLDERS_WAIT).unwrap();
    assert!(!repeated.changed);
    assert_eq!(repeated.paths, narrowed.paths);
    assert_eq!(fs::read(dir.join("index")).unwrap(), index);
    assert_eq!(read_folder_record(&dir).unwrap(), Some(record));
    assert_eq!(fs::read(log_file).unwrap(), log);
}

#[test]
fn widen_refuses_missing_path_before_adding_any_path() {
    let f = Fixture::new();
    run(&f.git, &["update-ref", "refs/heads/zone/red", f.head.as_str()]);
    let path = f.repo.path.join("request");
    make_request_folder_waiting(&setup(&f.git, &path), "red", "one", &paths(&["kit/zone"]), FOLDERS_WAIT).unwrap();
    let dir = f.git.git_dir(&path).unwrap();
    let before = fs::read(record_path(&dir)).unwrap();
    let index = fs::read(dir.join("index")).unwrap();
    let error = widen_waiting(&f.git, &path, &paths(&["other", "missing/file"]), &KillPidProbe, FOLDERS_WAIT).unwrap_err();
    assert!(matches!(&error, FolderError::Plan(_)), "{error:?}");
    assert!(error.to_string().contains("missing/file"), "{error}");
    assert_eq!(cone(&path), paths(&["kit/zone"]));
    assert_eq!(fs::read(record_path(&dir)).unwrap(), before);
    assert_eq!(fs::read(dir.join("index")).unwrap(), index);
    assert!(!path.join("other/file").exists());
}

#[test]
fn attempt_refuses_widen_and_narrow_without_changes() {
    let a = Attempts::with(1);
    let path = a.folder(1);
    let dir = a.f.git.git_dir(&path).unwrap();
    let record = fs::read(record_path(&dir)).unwrap();
    let index = fs::read(dir.join("index")).unwrap();
    for action in [widen_waiting, narrow_waiting] {
        assert!(matches!(action(&a.f.git, &path, &paths(&["other"]), &KillPidProbe, FOLDERS_WAIT),
            Err(FolderError::DifferentFolder { path: actual, .. }) if actual == path));
        assert_eq!(cone(&path), paths(&["kit/zone"]));
        assert_eq!(fs::read(record_path(&dir)).unwrap(), record);
        assert_eq!(fs::read(dir.join("index")).unwrap(), index);
        assert!(!path.join("other/file").exists());
    }
}

#[test]
fn zone_narrow_uses_caller_cone_and_widen_round_trips() {
    let f = Fixture::new();
    let path = f.repo.path.join("zone");
    make_zone_folder_waiting(&setup(&f.git, &path), "red", &paths(&["kit/zone", "other"]), Some(&f.head), FOLDERS_WAIT).unwrap();
    let dir = f.git.git_dir(&path).unwrap();
    let record = fs::read(record_path(&dir)).unwrap();
    let narrowed = narrow_waiting(&f.git, &path, &paths(&["needed/file", "Cargo.toml"]), &KillPidProbe, FOLDERS_WAIT).unwrap();
    assert!(narrowed.changed);
    assert_eq!(narrowed.paths, paths(&["needed"]));
    assert_eq!(cone(&path), narrowed.paths);
    let widened = widen_waiting(&f.git, &path, &paths(&["kit/dependency/file"]), &KillPidProbe, FOLDERS_WAIT).unwrap();
    assert!(widened.changed);
    assert_eq!(widened.paths, paths(&["kit/dependency", "needed"]));
    let again = narrow_waiting(&f.git, &path, &paths(&["needed/file", "Cargo.toml"]), &KillPidProbe, FOLDERS_WAIT).unwrap();
    assert!(again.changed);
    assert_eq!(again.paths, paths(&["needed"]));
    assert_eq!(cone(&path), again.paths);
    assert_eq!(fs::read(record_path(&dir)).unwrap(), record);
    assert!(!f.common.join("wuji/needs.jsonl").exists());
}
