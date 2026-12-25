// codechi:test zut
use crate::test_files::TestFiles;
use wuji_api::{FileSystem, GitFolder, GitObjects};
use wuji_types::TreeEntryKind::ExecutableFile;

#[test]
fn sparse_write() {
    let (git, files, dir, _) = TestFiles::sparse_worktree();
    let tree = git.tree_of_entries(&[("bin/run".into(), ExecutableFile, git.write_blob(b"run").unwrap())]).unwrap();
    git.set_index(&dir, &tree).unwrap();
    git.sparse_set(&dir, &["bin".into()]).unwrap();
    assert!(files.runnable(&dir.join("bin/run")));
}
