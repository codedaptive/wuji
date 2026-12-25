// codechi:test zut
use crate::test_files::TestFiles;
use wuji_api::{FileSystem, GitFolder, GitObjects};
use wuji_types::{FsEntryKind, TreeEntryKind::{ExecutableFile, Link}};

#[test]
fn sparse_write() {
    let (git, files, dir, _) = TestFiles::sparse_worktree();
    let tree = git.tree_of_entries(&[
        ("bin/run".into(), ExecutableFile, git.write_blob(b"run").unwrap()),
        ("bin/link".into(), Link, git.write_blob(b"target").unwrap()),
    ]).unwrap();
    git.set_index(&dir, &tree).unwrap();
    git.sparse_set(&dir, &["bin".into()]).unwrap();
    assert!(files.runnable(&dir.join("bin/run")));
    let path = dir.join("bin/link");
    let entry = files.entry(&path).unwrap().unwrap();
    assert_eq!(entry.kind, FsEntryKind::Link);
    assert_eq!(entry.target, Some("target".into()));
    git.sparse_set(&dir, &["src".into()]).unwrap();
    assert_eq!(files.entry(&path).unwrap(), None);
    files.write_link(&path, b"edited").unwrap();
    git.sparse_set(&dir, &["bin".into()]).unwrap();
    assert_eq!(files.entry(&path).unwrap().unwrap().target, Some("edited".into()));
    let run = dir.join("bin/run");
    files.write_whole(&path, b"target").unwrap();
    files.write_link(&run, b"run").unwrap();
    git.sparse_set(&dir, &["src".into()]).unwrap();
    assert_eq!(files.entry(&path).unwrap().unwrap().kind, FsEntryKind::File);
    assert_eq!(files.read(&path).unwrap(), Some(b"target".to_vec()));
    assert_eq!(files.entry(&run).unwrap().unwrap().target, Some("run".into()));
}
