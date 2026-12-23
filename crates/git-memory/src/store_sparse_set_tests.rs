// codechi:test zut
use std::path::PathBuf;
use crate::test_files::TestFiles;
use wuji_api::{FileSystem, GitFolder, GitRepo};
use wuji_types::{GitError, StatusPaths};

#[test]
fn sparse_set_files() {
    for (case, b, changed) in [
        ("empty", None, vec![]), ("clean", None, vec![]),
        ("edited", Some("edited\n"), vec![PathBuf::from("src2/b")]),
    ] {
        let (git, files, dir, tree) = TestFiles::sparse_worktree();
        if case != "empty" {
            git.worktree_fill(&dir).unwrap();
        }
        if case == "edited" {
            files.write_whole(&dir.join("src2/b"), b"edited\n").unwrap();
        }
        git.sparse_set(&dir, &["src".into()]).unwrap();
        for (name, text) in [
            ("top", Some("top\n")), ("src/a", Some("a\n")), ("src/deep/c", Some("c\n")),
            ("src2/b", b), ("other/d", None),
        ] {
            assert_eq!(files.read(&dir.join(name)).unwrap().as_deref(), text.map(str::as_bytes), "{case}: {name}");
        }
        assert_eq!(files.list(&dir.join("other")).unwrap(), None, "{case}");
        assert_eq!(git.index_tree(&dir).unwrap(), tree, "{case}");
        assert_eq!(git.sparse_list(&dir).unwrap(), [PathBuf::from("src")], "{case}");
        assert_eq!(git.status_paths(&dir).unwrap(), StatusPaths { changed, ..StatusPaths::default() }, "{case}");
    }
}

#[test]
fn sparse_set() {
    let (git, _) = TestFiles::repo();
    let dir = git.repo();
    git.sparse_set(dir, &["m".into()]).unwrap();
    for bad in ["", "a/..", "a//b"] {
        assert_eq!(git.sparse_set(dir, &["b".into(), bad.into()]).unwrap_err().code, None);
        assert_eq!(git.sparse_list(dir).unwrap(), [PathBuf::from("m")]);
    }
    git.sparse_set(dir, &["z".into(), "a".into(), "z".into()]).unwrap();
    assert_eq!(git.sparse_list(dir).unwrap(), [PathBuf::from("a"), PathBuf::from("z")]);

    for (indexed, expected, top, src) in [
        (true, Ok(()), Some("top\n"), Some("a\n")),
        (false, Err(GitError {
            args: ["read-tree", "-m", "-u", "HEAD"].map(String::from).into(),
            code: Some(128), stderr: "fatal: failed to unpack tree object HEAD".into(),
        }), None, None),
    ] {
        let (git, files, dir, _) = TestFiles::sparse_worktree();
        if indexed {
            git.sparse_set(&dir, &["other".into()]).unwrap();
        }
        git.zero_head(&dir).unwrap();
        let result = git.sparse_set(&dir, &["z".into(), "src".into(), "z".into()]);
        assert_eq!(result, expected, "indexed: {indexed}");
        assert_eq!(git.sparse_list(&dir).unwrap(), [PathBuf::from("src"), PathBuf::from("z")]);
        for (name, text) in [("top", top), ("src/a", src), ("other/d", None)] {
            assert_eq!(files.read(&dir.join(name)).unwrap().as_deref(), text.map(str::as_bytes), "{name}");
        }
    }
}
