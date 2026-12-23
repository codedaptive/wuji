// codechi:test zut
use std::path::Path;
use crate::test_files::TestFiles;
use wuji_api::{GitFolder, GitObjects};
use wuji_types::PathKind;

#[test]
fn path_kind() {
    let (git, _) = TestFiles::repo();
    let tree = git.tree_of_files(&[("dir/a".into(), git.write_blob(b"x").unwrap())]).unwrap();
    for (path, kind) in [("dir", Some(PathKind::Folder)), ("dir/a", Some(PathKind::File)),
        ("dir/missing", None), ("dir/../a", None), ("dir//a", None)] {
        assert_eq!(git.path_kind(&tree, Path::new(path)).unwrap(), kind, "{path}");
    }
    for path in ["", "dir/", "dir/\0"] {
        assert!(git.path_kind(&tree, Path::new(path)).is_err(), "{path}");
    }
}
