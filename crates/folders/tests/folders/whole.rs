//! Whole-tree and empty zone folders, exercised through the folders interface.
use crate::support::{run, run_output, setup, write, Fixture};
use folders::{make_attempts, make_request_folder, make_zone_folder, narrow, need, need_records, set_zone_paths, widen, FolderError};
use folders::record::record_path;
use gitio::Git;
use oplog::KillPidProbe;
use std::{fs, path::{Path, PathBuf}};

fn fixture() -> Fixture {
    let mut f = Fixture::new();
    write(&f.repo.path, "src/file", b"source\n");
    write(&f.repo.path, "sub/file", b"sub\n");
    run(&f.git, &["add", "-A"]);
    run(&f.git, &["commit", "-m", "add whole tree paths"]);
    f.head = f.git.rev_parse("HEAD").unwrap().unwrap();
    f
}

fn zone(f: &Fixture, path: &Path, paths: &[String]) {
    make_zone_folder(&setup(&f.git, path), "red", paths, Some(&f.head)).unwrap();
}

fn request(f: &Fixture, path: &Path) {
    run(&f.git, &["update-ref", "refs/heads/zone/red", f.head.as_str()]);
    make_request_folder(&setup(&f.git, path), "red", "one", &[".".into()]).unwrap();
}

fn files(path: &Path) -> Vec<PathBuf> {
    fn collect(root: &Path, dir: &Path, found: &mut Vec<PathBuf>) {
        for entry in fs::read_dir(dir).unwrap() {
            let entry = entry.unwrap();
            let path = entry.path();
            if path == root.join(".git") { continue; }
            if path.is_dir() { collect(root, &path, found); }
            else { found.push(path.strip_prefix(root).unwrap().to_owned()); }
        }
    }
    let mut found = Vec::new();
    collect(path, path, &mut found);
    found.sort();
    found
}

fn assert_whole(path: &Path) {
    let git = Git::new(path);
    assert!(!run_output(&git, &["sparse-checkout", "list"]).status.success());
    assert_eq!(run(&git, &["status", "--porcelain"]), b"");
    assert_eq!(files(path), ["Cargo.toml", "README", "kit/dependency/file", "kit/zone/conflict", "kit/zone/file", "needed/file", "other/file", "src/file", "sub/file"].map(PathBuf::from));
}

#[test]
fn make_zone_whole_and_repeat() {
    let f = fixture();
    let path = f.repo.path.join("zone-folder");
    let s = setup(&f.git, &path);
    let made = make_zone_folder(&s, "red", &[".".into()], Some(&f.head)).unwrap();
    assert_eq!(made.work_order_paths, ["."]);
    assert_whole(&path);
    write(&path, "sub/file", b"local edit\n");
    assert_eq!(make_zone_folder(&s, "red", &[".".into()], Some(&f.head)).unwrap(), made);
    assert_eq!(fs::read(path.join("sub/file")).unwrap(), b"local edit\n");
    assert!(!run_output(&Git::new(&path), &["sparse-checkout", "list"]).status.success());
}

#[test]
fn make_request_whole_and_repeat() {
    let f = fixture();
    run(&f.git, &["update-ref", "refs/heads/zone/red", f.head.as_str()]);
    let path = f.repo.path.join("request-folder");
    let s = setup(&f.git, &path);
    let made = make_request_folder(&s, "red", "one", &["./".into()]).unwrap();
    assert_eq!(made.work_order_paths, ["."]);
    assert_whole(&path);
    write(&path, "sub/file", b"local edit\n");
    assert_eq!(make_request_folder(&s, "red", "one", &["./".into()]).unwrap(), made);
    assert_eq!(fs::read(path.join("sub/file")).unwrap(), b"local edit\n");
    assert!(!run_output(&Git::new(&path), &["sparse-checkout", "list"]).status.success());
}

#[test]
fn make_attempts_whole() {
    let f = fixture();
    let path = f.repo.path.join("request-folder");
    request(&f, &path);
    let records = make_attempts(&setup(&f.git, &path), "red", "one", &[".".into()], 1).unwrap();
    assert_eq!(records.len(), 1);
    assert_eq!(records[0].work_order_paths, ["."]);
    assert_whole(&path.join("try-1"));
}

#[test]
fn widen_whole() {
    let f = fixture();
    let path = f.repo.path.join("request-folder");
    request(&f, &path);
    let record = record_path(&f.git.git_dir(&path).unwrap());
    let before = fs::read(&record).unwrap();
    let result = widen(&f.git, &path, &["sub".into()], &KillPidProbe).unwrap();
    assert_eq!(result.paths, ["."]);
    assert!(!result.changed);
    match widen(&f.git, &path, &[".".into()], &KillPidProbe) {
        Err(FolderError::Plan(e)) => assert!(e.reason.contains("\".\""), "{}", e.reason),
        other => panic!("expected Plan, got {other:?}"),
    }
    assert_eq!(fs::read(record).unwrap(), before);
    assert_whole(&path);
}

#[test]
fn need_whole() {
    let f = fixture();
    let path = f.repo.path.join("request-folder");
    request(&f, &path);
    let result = need(&f.git, &path, "sub", "test-actor", &KillPidProbe).unwrap();
    assert_eq!(result.needed_paths, ["sub"]);
    let log = need_records(&f.git).unwrap();
    assert_eq!(log.unreadable, 0);
    assert_eq!(log.records.len(), 1);
    assert_eq!(log.records[0].path, "sub");
    assert_eq!(log.records[0].actor, "test-actor");
    assert_eq!(fs::read(f.common.join("wuji/needs.jsonl")).unwrap().iter().filter(|&&b| b == b'\n').count(), 1);
    let record = record_path(&f.git.git_dir(&path).unwrap());
    let before = fs::read(&record).unwrap();
    match need(&f.git, &path, ".", "test-actor", &KillPidProbe) {
        Err(FolderError::Plan(e)) => assert!(e.reason.contains("\".\""), "{}", e.reason),
        other => panic!("expected Plan, got {other:?}"),
    }
    assert_eq!(fs::read(record).unwrap(), before);
    assert_whole(&path);
}

#[test]
fn narrow_whole_request_and_zone() {
    for (is_zone, given) in [(false, vec![]), (true, vec![".".into()])] {
        let f = fixture();
        let path = f.repo.path.join("folder");
        if is_zone { zone(&f, &path, &[".".into()]); } else { request(&f, &path); }
        let result = narrow(&f.git, &path, &given, &KillPidProbe).unwrap();
        assert_eq!(result.paths, ["."], "zone={is_zone}");
        assert!(!result.changed, "zone={is_zone}");
        assert_whole(&path);
    }
}

#[test]
fn set_zone_paths_to_whole_refuses_dirty_without_changes() {
    let f = fixture();
    let path = f.repo.path.join("folder");
    zone(&f, &path, &["src".into()]);
    write(&path, "src/file", b"local edit\n");
    let record = record_path(&f.git.git_dir(&path).unwrap());
    let before = fs::read(&record).unwrap();
    let git = Git::new(&path);
    let cone = run(&git, &["sparse-checkout", "list"]);
    let before_files = files(&path);
    match set_zone_paths(&f.git, &path, &[".".into()], &KillPidProbe) {
        Err(FolderError::Plan(e)) => assert!(e.reason.contains(&path.display().to_string()), "{}", e.reason),
        other => panic!("expected Plan, got {other:?}"),
    }
    assert_eq!(fs::read(record).unwrap(), before);
    assert_eq!(run(&git, &["sparse-checkout", "list"]), cone);
    assert_eq!(fs::read(path.join("src/file")).unwrap(), b"local edit\n");
    assert_eq!(files(&path), before_files);
}

#[test]
fn set_zone_paths_from_whole_to_sparse() {
    let f = fixture();
    let path = f.repo.path.join("folder");
    zone(&f, &path, &[".".into()]);
    let record = set_zone_paths(&f.git, &path, &["src".into()], &KillPidProbe).unwrap();
    assert_eq!(record.work_order_paths, ["src"]);
    assert_eq!(run(&Git::new(&path), &["sparse-checkout", "list"]), b"src\n");
    assert!(path.join("src/file").is_file());
    assert!(!path.join("sub/file").exists());
}

#[test]
fn make_zone_with_no_paths_holds_only_root_files() {
    let f = fixture();
    let path = f.repo.path.join("folder");
    let record = make_zone_folder(&setup(&f.git, &path), "red", &[], Some(&f.head)).unwrap();
    assert!(record.work_order_paths.is_empty());
    assert_eq!(files(&path), ["Cargo.toml", "README"].map(PathBuf::from));
    assert_eq!(run(&Git::new(&path), &["sparse-checkout", "list"]), b"");
    assert_eq!(run(&Git::new(&path), &["status", "--porcelain"]), b"");
}
