// codechi:test zit
use crate::attempt_support::Attempts;
use crate::maintenance_support::child;
use crate::support::Fixture;
use folders::record::record_path;
use folders::{read_recorded_base, read_zone_merge, rewrite_request_base};
use std::path::PathBuf;
use wuji_api::{FileSystem, GitFolder, GitRepo};
use wuji_types::{FolderError, RecordedBase};

fn plain_worktree(f: &Fixture) -> (PathBuf, PathBuf) {
    let plain = f.top.join("plain");
    f.git.worktree_add(&plain, &f.head, None).unwrap();
    let dir = f.git.git_dir(&plain).unwrap();
    (plain, dir)
}

#[test]
fn read_folder_record_is_none_without_a_record() {
    let f = Fixture::new();
    let (_, dir) = plain_worktree(&f);
    assert_eq!(folders::make::read_folder_record(&*f.files, &dir).unwrap(), None);
}

#[test]
fn read_recorded_base_is_none_without_a_record_and_an_error_for_one_that_does_not_decode() {
    let f = Fixture::new();
    let (_, dir) = plain_worktree(&f);
    assert_eq!(read_recorded_base(&*f.files, &dir).unwrap(), None);
    let file = record_path(&dir);
    f.files.write_whole(&file, b"{\"kind\":\"request\"}\n").unwrap();
    let result = read_recorded_base(&*f.files, &dir);
    assert!(matches!(&result, Err(FolderError::Record { path, .. }) if path == &file), "{result:?}");
}

#[test]
fn read_zone_merge_is_none_without_a_record_and_an_error_for_a_malformed_merge() {
    let f = Fixture::new();
    let (_, dir) = plain_worktree(&f);
    assert_eq!(read_zone_merge(&*f.files, &dir).unwrap(), None);
    let file = record_path(&dir);
    for (case, partners) in [("no partners", ""), ("malformed partner", "\"p:nope\"")] {
        let text = format!(
            r#"{{"kind":"zone","zone":"red","request":null,"base":"{0}","work_order_paths":[],"needed_paths":[],"parent":null,"merge":{{"base":"{0}","partners":[{partners}]}}}}"#,
            f.head,
        );
        f.files.write_whole(&file, text.as_bytes()).unwrap();
        let result = read_zone_merge(&*f.files, &dir);
        assert!(matches!(&result, Err(FolderError::Record { path, .. }) if path == &file), "{case}: {result:?}");
    }
}

#[test]
fn rewrite_request_base_refuses_an_attempt_and_a_worktree_without_a_record() {
    let a = Attempts::with(1);
    let f = &a.f;
    let base = RecordedBase { base: child(f, "new base"), partners: vec![] };

    let attempt = a.folder(1);
    let file = record_path(&f.git.git_dir(&attempt).unwrap());
    let before = f.files.read(&file).unwrap().unwrap();
    let result = rewrite_request_base(f.git, &*f.files, &attempt, &base);
    assert!(matches!(&result, Err(FolderError::AttemptFolder { path, k: 1 }) if path == &attempt), "{result:?}");
    assert_eq!(f.files.read(&file).unwrap().unwrap(), before);

    let (plain, dir) = plain_worktree(f);
    let result = rewrite_request_base(f.git, &*f.files, &plain, &base);
    assert!(matches!(&result, Err(FolderError::NotAFolder { path, .. }) if path == &plain), "{result:?}");
    assert_eq!(f.files.read(&record_path(&dir)).unwrap(), None);
}
