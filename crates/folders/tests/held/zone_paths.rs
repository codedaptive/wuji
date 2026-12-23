// codechi:test rit
use crate::support::folder_log;
use wuji_system::System;
use crate::support::{run, run_output, setup, write, Fixture};
use folders::{make_zone_folder_waiting, set_zone_paths_waiting, FolderError};
use crate::FOLDERS_WAIT;
use folders::record::record_path;
use gitio::Git;
use std::fs;
use std::path::{Path, PathBuf};

fn paths(given: &[&str]) -> Vec<String> { given.iter().map(|path| (*path).into()).collect() }

fn local(folder: &Path) -> Git { Git::new(folder.to_owned()) }

fn zone_folder(given: &[&str]) -> (Fixture, PathBuf) {
    let f = Fixture::new();
    let path = f.repo.path.join("folder");
    make_zone_folder_waiting(&setup(&f.git, &path), folder_log!(f), "red", &paths(given), Some(&f.head), FOLDERS_WAIT).unwrap();
    (f, path)
}

fn cone(folder: &Path) -> String {
    String::from_utf8(run(&local(folder), &["sparse-checkout", "list"])).unwrap()
}

fn lock_free(f: &Fixture) -> bool { !f.common.join("wuji/locks/folders.lock").exists() }

#[test]
fn a_zone_folder_with_unmerged_entries_is_refused_as_not_saved_with_record_cone_and_files_unchanged() {
    let (f, path) = zone_folder(&["kit/zone"]);
    let zone = local(&path);
    write(&path, "kit/zone/conflict", b"zone side\n");
    run(&zone, &["add", "kit/zone/conflict"]);
    run(&zone, &["commit", "-m", "zone change"]);
    write(&f.repo.path, "kit/zone/conflict", b"other side\n");
    run(&f.git, &["add", "kit/zone/conflict"]);
    run(&f.git, &["commit", "-m", "other change"]);
    let other = f.git.rev_parse("HEAD").unwrap().unwrap();
    let out = run_output(&zone, &["merge", other.as_str()]);
    assert_eq!(out.status.code(), Some(1));
    assert!(!run(&zone, &["ls-files", "--unmerged"]).is_empty());
    let git_dir = f.git.git_dir(&path).unwrap();
    let record = fs::read(record_path(&git_dir)).unwrap();
    let index = fs::read(git_dir.join("index")).unwrap();
    let conflict = fs::read(path.join("kit/zone/conflict")).unwrap();
    match set_zone_paths_waiting(&f.git, folder_log!(f), &System, &path, &paths(&["kit/dependency", "kit/zone"]), FOLDERS_WAIT) {
        Err(FolderError::NotSaved { path: actual }) => assert_eq!(actual, path),
        other => panic!("expected NotSaved: {other:?}"),
    }
    assert_eq!(fs::read(record_path(&git_dir)).unwrap(), record);
    assert_eq!(fs::read(git_dir.join("index")).unwrap(), index);
    assert_eq!(fs::read(path.join("kit/zone/conflict")).unwrap(), conflict);
    assert_eq!(cone(&path), "kit/zone\n");
    assert!(!path.join("kit/dependency/file").exists());
    assert!(lock_free(&f));
}
