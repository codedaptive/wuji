// codechi:test rit
//! Whole-tree and empty zone folders, exercised through the folders interface.
use super::maintenance_support::{caller, ACTOR};
use crate::support::{run, run_output, setup, write, Fixture};
use folders::{make_attempts_waiting, make_request_folder_waiting, make_zone_folder_waiting, narrow_waiting, need_waiting, need_records, remake_orphans, set_zone_paths_waiting, widen_waiting, FolderError};
use crate::FOLDERS_WAIT;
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
    make_zone_folder_waiting(&setup(&f.git, path), "red", paths, Some(&f.head), FOLDERS_WAIT).unwrap();
}

fn request(f: &Fixture, path: &Path) {
    run(&f.git, &["update-ref", "refs/heads/zone/red", f.head.as_str()]);
    make_request_folder_waiting(&setup(&f.git, path), "red", "one", &[".".into()], FOLDERS_WAIT).unwrap();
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
    assert!(!git.is_sparse(path).unwrap());
    assert!(!run_output(&git, &["sparse-checkout", "list"]).status.success());
    assert_eq!(run(&git, &["status", "--porcelain"]), b"");
    assert_eq!(files(path), ["Cargo.toml", "README", "kit/dependency/file", "kit/zone/conflict", "kit/zone/file", "needed/file", "other/file", "src/file", "sub/file"].map(PathBuf::from));
}

#[cfg(unix)]
#[test]
fn repeat_finishes_interrupted_whole_zone_and_request_fill() {
    use crate::support::{assert_child_passed, shim_child};
    use folders::make::read_folder_record;
    use oplog::oplog_path;

    for request in [false, true] {
        let f = fixture();
        if request { run(&f.git, &["update-ref", "refs/heads/zone/red", f.head.as_str()]); }
        let path = f.repo.path.join("folder");
        let marker = f.common.join("fill-interrupted");
        let output = shim_child("whole::interrupted_whole_fill_child", &f.common.join("shim-interrupt-whole-fill"), br#"if [ "$(git_word 1 "$@")" = read-tree ]; then
  for arg in "$@"; do
    if [ "$arg" = --reset ]; then
      directory=$("$real_git" -C "$WUJI_TEST_FOLDER" rev-parse --absolute-git-dir)
      test -s "$directory/wuji-folder.json"
      printf 'record-before-fill\n' >"$WUJI_TEST_FILL_MARKER"
      exit 75
    fi
  done
fi
exec "$real_git" "$@"
"#)
            .env("WUJI_TEST_FILL_MARKER", &marker)
            .env("WUJI_TEST_REPO", &f.repo.path).env("WUJI_TEST_FOLDER", &path)
            .env("WUJI_TEST_HEAD", f.head.as_str()).env("WUJI_TEST_REQUEST", if request { "1" } else { "0" })
            .output().unwrap();
        assert_child_passed(&output);
        assert_eq!(fs::read(marker).unwrap(), b"record-before-fill\n");
        let git_dir = f.git.git_dir(&path).unwrap();
        let before_record = read_folder_record(&git_dir).unwrap().unwrap();
        assert_eq!(before_record.work_order_paths, ["."]);
        let record_bytes = fs::read(record_path(&git_dir)).unwrap();
        assert!(!Git::new(&path).is_sparse(&path).unwrap());
        assert!(!path.join("sub/file").exists());
        assert!(!f.common.join("wuji/locks/folders.lock").exists());
        let before_log = fs::read(oplog_path(&f.common)).unwrap();
        let s = setup(&f.git, &path);
        let paths = [".".into()];
        let result = if request { make_request_folder_waiting(&s, "red", "one", &paths, FOLDERS_WAIT).unwrap() }
            else { make_zone_folder_waiting(&s, "red", &paths, Some(&f.head), FOLDERS_WAIT).unwrap() };
        assert_eq!(result, before_record);
        assert_eq!(fs::read(record_path(&git_dir)).unwrap(), record_bytes);
        assert_eq!(fs::read(oplog_path(&f.common)).unwrap(), before_log);
        assert_eq!(f.git.worktree_list().unwrap().len(), 2);
        assert_whole(&path);
    }
}

#[cfg(unix)]
#[test]
#[ignore = "runs only as the shimmed child of repeat_finishes_interrupted_whole_zone_and_request_fill"]
fn interrupted_whole_fill_child() {
    use gitio::Oid;
    let path = |name| PathBuf::from(std::env::var_os(name).unwrap());
    let git = Git::new(path("WUJI_TEST_REPO"));
    let head = Oid::parse(&std::env::var("WUJI_TEST_HEAD").unwrap()).unwrap();
    let s = setup(&git, &path("WUJI_TEST_FOLDER"));
    let paths = [".".into()];
    let result = if std::env::var("WUJI_TEST_REQUEST").unwrap() == "1" { make_request_folder_waiting(&s, "red", "one", &paths, FOLDERS_WAIT) }
        else { make_zone_folder_waiting(&s, "red", &paths, Some(&head), FOLDERS_WAIT) };
    assert!(matches!(result, Err(FolderError::Git(_))), "{result:?}");
}

#[test]
fn make_zone_whole_and_repeat() {
    let f = fixture();
    let path = f.repo.path.join("zone-folder");
    let s = setup(&f.git, &path);
    let made = make_zone_folder_waiting(&s, "red", &[".".into()], Some(&f.head), FOLDERS_WAIT).unwrap();
    assert_eq!(made.work_order_paths, ["."]);
    assert_whole(&path);
    write(&path, "sub/file", b"local edit\n");
    assert_eq!(make_zone_folder_waiting(&s, "red", &[".".into()], Some(&f.head), FOLDERS_WAIT).unwrap(), made);
    assert_eq!(fs::read(path.join("sub/file")).unwrap(), b"local edit\n");
    assert!(!run_output(&Git::new(&path), &["sparse-checkout", "list"]).status.success());
}

#[test]
fn make_request_whole_and_repeat() {
    let f = fixture();
    run(&f.git, &["update-ref", "refs/heads/zone/red", f.head.as_str()]);
    let path = f.repo.path.join("request-folder");
    let s = setup(&f.git, &path);
    let made = make_request_folder_waiting(&s, "red", "one", &["./".into()], FOLDERS_WAIT).unwrap();
    assert_eq!(made.work_order_paths, ["."]);
    assert_whole(&path);
    write(&path, "sub/file", b"local edit\n");
    assert_eq!(make_request_folder_waiting(&s, "red", "one", &["./".into()], FOLDERS_WAIT).unwrap(), made);
    assert_eq!(fs::read(path.join("sub/file")).unwrap(), b"local edit\n");
    assert!(!run_output(&Git::new(&path), &["sparse-checkout", "list"]).status.success());
}

#[test]
fn make_attempts_whole() {
    let f = fixture();
    let path = f.repo.path.join("request-folder");
    request(&f, &path);
    let records = make_attempts_waiting(&setup(&f.git, &path), "red", "one", &[".".into()], 1, FOLDERS_WAIT).unwrap();
    assert_eq!(records.len(), 1);
    assert_eq!(records[0].work_order_paths, ["."]);
    assert_whole(&path.join("try-1"));
}

#[test]
fn remake_orphans_whole_attempt_keeps_files_and_index() {
    let f = fixture();
    let path = f.repo.path.join("request-folder");
    request(&f, &path);
    make_attempts_waiting(&setup(&f.git, &path), "red", "one", &[".".into()], 1, FOLDERS_WAIT).unwrap();
    let attempt = path.join("try-1");
    let git = Git::new(&attempt);
    write(&attempt, "src/file", b"saved in snapshot\n");
    run(&git, &["add", "src/file"]);
    let tree = String::from_utf8(run(&git, &["write-tree"])).unwrap();
    let parent = String::from_utf8(run(&git, &["rev-parse", "HEAD"])).unwrap();
    let snap = String::from_utf8(run(&git, &["commit-tree", tree.trim(), "-p", parent.trim(), "-m", "snapshot"])).unwrap();
    run(&f.git, &["update-ref", "refs/wuji/trysnap/red/one/1", snap.trim()]);
    run(&git, &["reset", "-q"]);
    write(&attempt, "sub/file", b"local edit\n");
    let before = files(&attempt);
    run(&f.git, &["update-ref", "-d", "refs/heads/try/red/one/1"]);
    let remade = caller(&f.git, &f.common, || remake_orphans(&f.git, "red", "one", ACTOR)).unwrap();
    assert_eq!(remade, [gitio::git_path(&fs::canonicalize(&attempt).unwrap())]);
    assert_eq!(run(&git, &["write-tree"]), tree.as_bytes());
    assert_eq!(fs::read(attempt.join("src/file")).unwrap(), b"saved in snapshot\n");
    assert_eq!(fs::read(attempt.join("sub/file")).unwrap(), b"local edit\n");
    assert_eq!(files(&attempt), before);
    assert!(!run_output(&git, &["sparse-checkout", "list"]).status.success());
    assert_eq!(run(&git, &["status", "--porcelain"]), b" M sub/file\n");
    write(&attempt, "sub/file", b"sub\n");
    assert_whole(&attempt);
}

#[test]
fn widen_whole() {
    let f = fixture();
    let path = f.repo.path.join("request-folder");
    request(&f, &path);
    let record = record_path(&f.git.git_dir(&path).unwrap());
    let before = fs::read(&record).unwrap();
    let result = widen_waiting(&f.git, &path, &["sub".into()], &KillPidProbe, FOLDERS_WAIT).unwrap();
    assert_eq!(result.paths, ["."]);
    assert!(!result.changed);
    match widen_waiting(&f.git, &path, &[".".into()], &KillPidProbe, FOLDERS_WAIT) {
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
    let result = need_waiting(&f.git, &path, &["sub".into()], "test-actor", &KillPidProbe, FOLDERS_WAIT).unwrap();
    assert_eq!(result.record.needed_paths, ["sub"]);
    let log = need_records(&f.git).unwrap();
    assert_eq!(log.unreadable, 0);
    assert_eq!(log.records.len(), 1);
    assert_eq!(log.records[0].path, "sub");
    assert_eq!(log.records[0].actor, "test-actor");
    assert_eq!(fs::read(f.common.join("wuji/needs.jsonl")).unwrap().iter().filter(|&&b| b == b'\n').count(), 1);
    let record = record_path(&f.git.git_dir(&path).unwrap());
    let before = fs::read(&record).unwrap();
    match need_waiting(&f.git, &path, &[".".into()], "test-actor", &KillPidProbe, FOLDERS_WAIT) {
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
        let result = narrow_waiting(&f.git, &path, &given, &KillPidProbe, FOLDERS_WAIT).unwrap();
        assert_eq!(result.paths, ["."], "zone={is_zone}");
        assert!(!result.changed, "zone={is_zone}");
        assert_whole(&path);
    }
}

#[test]
fn narrow_whole_zone_to_sparse_keeps_record() {
    let f = fixture();
    let path = f.repo.path.join("folder");
    zone(&f, &path, &[".".into()]);
    let record = record_path(&f.git.git_dir(&path).unwrap());
    let before = fs::read(&record).unwrap();
    let result = narrow_waiting(&f.git, &path, &["src".into()], &KillPidProbe, FOLDERS_WAIT).unwrap();
    assert_eq!(result.paths, ["src"]);
    assert!(result.changed);
    let git = Git::new(&path);
    assert!(git.is_sparse(&path).unwrap());
    assert_eq!(run(&git, &["sparse-checkout", "list"]), b"src\n");
    assert!(path.join("src/file").is_file());
    assert!(!path.join("sub/file").exists());
    assert_eq!(fs::read(&record).unwrap(), before);
}

#[test]
fn repeat_whole_zone_make_preserves_narrowed_cone() {
    let f = fixture();
    let path = f.repo.path.join("folder");
    zone(&f, &path, &[".".into()]);
    let record = record_path(&f.git.git_dir(&path).unwrap());
    let before = fs::read(&record).unwrap();
    narrow_waiting(&f.git, &path, &["src".into()], &KillPidProbe, FOLDERS_WAIT).unwrap();
    let before_files = files(&path);

    let result = make_zone_folder_waiting(
        &setup(&f.git, &path), "red", &[".".into()], Some(&f.head), FOLDERS_WAIT,
    ).unwrap();
    assert_eq!(result.work_order_paths, ["."]);
    assert_eq!(fs::read(record).unwrap(), before);
    assert_eq!(files(&path), before_files);
    let git = Git::new(&path);
    assert!(git.is_sparse(&path).unwrap());
    assert_eq!(run(&git, &["sparse-checkout", "list"]), b"src\n");
    assert!(path.join("src/file").is_file());
    assert!(!path.join("sub/file").exists());
}

#[test]
fn set_zone_paths_whole_to_whole_keeps_files() {
    let f = fixture();
    let path = f.repo.path.join("folder");
    zone(&f, &path, &[".".into()]);
    let record = record_path(&f.git.git_dir(&path).unwrap());
    let before = fs::read(&record).unwrap();
    let before_files = files(&path);
    write(&path, "sub/file", b"local edit\n");
    let result = set_zone_paths_waiting(&f.git, &path, &[".".into()], &KillPidProbe, FOLDERS_WAIT).unwrap();
    assert_eq!(result.work_order_paths, ["."]);
    assert_eq!(fs::read(record).unwrap(), before);
    assert_eq!(fs::read(path.join("sub/file")).unwrap(), b"local edit\n");
    assert_eq!(files(&path), before_files);
    assert!(!run_output(&Git::new(&path), &["sparse-checkout", "list"]).status.success());
}

#[test]
fn set_zone_paths_to_whole_preserves_edits_and_repeat() {
    let f = fixture();
    let path = f.repo.path.join("folder");
    zone(&f, &path, &["src".into()]);
    write(&path, "src/file", b"local edit\n");
    let record = record_path(&f.git.git_dir(&path).unwrap());
    let git = Git::new(&path);
    let result = set_zone_paths_waiting(&f.git, &path, &[".".into()], &KillPidProbe, FOLDERS_WAIT).unwrap();
    assert_eq!(result.work_order_paths, ["."]);
    assert!(!run_output(&git, &["sparse-checkout", "list"]).status.success());
    assert_eq!(fs::read(path.join("src/file")).unwrap(), b"local edit\n");
    let before_files = files(&path);
    assert_eq!(before_files, ["Cargo.toml", "README", "kit/dependency/file", "kit/zone/conflict", "kit/zone/file", "needed/file", "other/file", "src/file", "sub/file"].map(PathBuf::from));
    let before_contents: Vec<_> = before_files.iter().map(|file| fs::read(path.join(file)).unwrap()).collect();
    let before_record = fs::read(&record).unwrap();
    assert_eq!(set_zone_paths_waiting(&f.git, &path, &[".".into()], &KillPidProbe, FOLDERS_WAIT).unwrap(), result);
    assert_eq!(fs::read(&record).unwrap(), before_record);
    assert_eq!(files(&path), before_files);
    for (file, contents) in before_files.iter().zip(before_contents) {
        assert_eq!(fs::read(path.join(file)).unwrap(), contents);
    }
    assert_eq!(fs::read(path.join("src/file")).unwrap(), b"local edit\n");
    assert!(!run_output(&git, &["sparse-checkout", "list"]).status.success());
}

#[test]
fn set_zone_paths_from_whole_to_sparse() {
    let f = fixture();
    let path = f.repo.path.join("folder");
    zone(&f, &path, &[".".into()]);
    let record = set_zone_paths_waiting(&f.git, &path, &["src".into()], &KillPidProbe, FOLDERS_WAIT).unwrap();
    assert_eq!(record.work_order_paths, ["src"]);
    assert_eq!(run(&Git::new(&path), &["sparse-checkout", "list"]), b"src\n");
    assert!(path.join("src/file").is_file());
    assert!(!path.join("sub/file").exists());
}

#[test]
fn make_zone_with_no_paths_holds_only_root_files() {
    let f = fixture();
    let path = f.repo.path.join("folder");
    let record = make_zone_folder_waiting(&setup(&f.git, &path), "red", &[], Some(&f.head), FOLDERS_WAIT).unwrap();
    assert!(record.work_order_paths.is_empty());
    assert_eq!(files(&path), ["Cargo.toml", "README"].map(PathBuf::from));
    assert_eq!(run(&Git::new(&path), &["sparse-checkout", "list"]), b"");
    assert_eq!(run(&Git::new(&path), &["status", "--porcelain"]), b"");
}
