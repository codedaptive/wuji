// codechi:test zut
use crate::test_files::TestFiles;
use wuji_api::{FileSystem, GitRepo};

#[test]
fn walk_folder() {
    let (git, files) = TestFiles::repo();
    use crate::walk_folder::walk_folder;
    let dir = git.repo();
    assert!(walk_folder(files.as_ref(), dir, &[]).unwrap().is_empty());
    for path in [".git/config", "one/sub/a", "one/b", "onex/c", "x/.git", "skip", "root"] {
        files.write_whole(&dir.join(path), path.as_bytes()).unwrap();
    }
    let got = walk_folder(files.as_ref(), dir, &["one".into(), "skip".into()]).unwrap();
    assert_eq!(got, [("onex/c".into(), b"onex/c".to_vec()), ("x/.git".into(), b"x/.git".to_vec()),
        ("root".into(), b"root".to_vec())].into());
}
