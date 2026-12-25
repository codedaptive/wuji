// codechi:test zut
use crate::test_files::TestFiles;
use wuji_api::{FileSystem, GitFolder, GitObjects, GitRepo};
use wuji_types::{GitError, TreeEntryKind::{ExecutableFile, Link}};

#[test]
fn write_blob_paths() {
    let (git, files) = TestFiles::repo();
    let root = git.repo();
    git.sparse_set(root, &["keep".into()]).unwrap();
    let keep = ("keep".into(), git.write_blob(b"unchanged").unwrap());
    let replacement = ("dir/a".into(), git.write_blob(b"replacement").unwrap());
    let source = git.tree_of_files(std::slice::from_ref(&replacement)).unwrap();
    let commit = git.commit_tree(&source, &[], "source", None, None).unwrap();
    let index = git.tree_of_files(&[keep.clone(), ("dir/a".into(), git.write_blob(b"staged").unwrap())]).unwrap();
    let updated = git.tree_of_files(&[keep, replacement]).unwrap();
    for (from, paths, error, expected, text) in [
        (&source, vec!["dir/a"], None, &updated, "replacement"),
        (&commit, vec!["dir/a"], None, &updated, "replacement"),
        (&source, vec![], None, &index, "local"),
        (&source, vec!["dir/a", "missing"], Some("missing"), &index, "local"),
        (&source, vec!["dir/a", "dir"], Some("dir"), &index, "local"),
        (&source, vec!["dir/a", "../a"], Some("../a"), &index, "local"),
    ] {
        git.set_index(root, &index).unwrap();
        files.write_whole(&root.join("dir/a"), b"local").unwrap();
        let result = git.write_blob_paths(root, from, &paths.iter().map(Into::into).collect::<Vec<_>>());
        assert_eq!(result, error.map_or(Ok(()), |p| Err(GitError::refusal(vec![], format!("not in tree: {p}")))), "{paths:?}");
        assert_eq!(&git.index_tree(root).unwrap(), expected, "{paths:?}");
        assert_eq!(files.read(&root.join("dir/a")).unwrap().as_deref(), Some(text.as_bytes()), "{paths:?}");
    }

    let link = ("keep".into(), Link, git.write_blob(b"dir/a").unwrap());
    let executable = ("dir/a".into(), ExecutableFile, git.write_blob(b"run").unwrap());
    git.set_index(root, &git.tree_of_entries(std::slice::from_ref(&link)).unwrap()).unwrap();
    let source = git.tree_of_entries(std::slice::from_ref(&executable)).unwrap();
    git.write_blob_paths(root, &source, &["dir/a".into()]).unwrap();
    assert_eq!(git.index_tree(root).unwrap(), git.tree_of_entries(&[link, executable]).unwrap());
}
