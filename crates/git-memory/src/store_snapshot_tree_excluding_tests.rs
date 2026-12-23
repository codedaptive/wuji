// codechi:test zut
use crate::{test_files::TestFiles, GitMemory};
use wuji_api::{FileSystem, GitFolder, GitObjects, GitRepo};
use wuji_types::{Exclude, GitError};

#[test]
fn snapshot_tree_excluding() {
    let (git, files) = TestFiles::repo();
    let root = git.repo();
    let tree = |entries: &[(&str, &str)]| {
        git.tree_of_files(&entries.iter().map(|(path, text)| {
            (path.to_string(), git.write_blob(text.as_bytes()).unwrap())
        }).collect::<Vec<_>>()).unwrap()
    };
    let base = tree(&[("dir/a", "base"), ("far/x", "saved"), ("gone", "deleted"), ("outside", "saved")]);
    git.set_index(root, &base).unwrap();
    git.sparse_set(root, &["dir".into(), "gone".into()]).unwrap();
    for (path, bytes) in [("dir/a", "edit"), ("dir/b", "new"), ("far/x", "local"), ("outside", "local")] {
        files.write_whole(&root.join(path), bytes.as_bytes()).unwrap();
    }
    for (exclude, expected) in [
        (vec![], tree(&[("dir/a", "edit"), ("dir/b", "new"), ("far/x", "saved"), ("outside", "local")])),
        (vec![Exclude::Folder("dir".into())], tree(&[("dir/a", "base"), ("far/x", "saved"), ("outside", "local")])),
        (vec![Exclude::Path("dir/a".into())], tree(&[("dir/a", "base"), ("dir/b", "new"), ("far/x", "saved"), ("outside", "local")])),
        (vec![Exclude::Path("dir".into())], tree(&[("dir/a", "edit"), ("dir/b", "new"), ("far/x", "saved"), ("outside", "local")])),
    ] {
        assert_eq!(git.snapshot_tree_excluding(&base, &exclude), Ok(expected), "{exclude:?}");
        assert_eq!(git.index_tree(root).unwrap(), base);
        assert_eq!(git.head(root).unwrap().1, None);
    }
    for bad in ["", "a/./b", "../a", "/a", "a/", "a//b", "a\0b"] {
        let error = git.snapshot_tree_excluding(&base, &[Exclude::Folder(bad.into())]).unwrap_err();
        assert_eq!(error, GitError::refusal(vec![], format!("invalid exclude: {bad}")));
    }
    assert_eq!(GitMemory::new(root).snapshot_tree_excluding(&base, &[]),
        Err(GitError::refusal(vec![], "git-memory holds no files: snapshot_tree_excluding needs a FileSystem")));
}
