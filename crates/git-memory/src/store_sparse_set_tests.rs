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
    for (bad, message) in [
        ("", "not a usable path: \"\""),
        ("-x", "not a usable path: \"-x\""),
        ("a\nb", "not a usable path: \"a\\nb\""),
        ("a\rb", "not a usable path: \"a\\rb\""),
        ("a\0b", "not a usable path: \"a\\0b\""),
    ] {
        assert_eq!(git.sparse_set(dir, &["b".into(), bad.into()]), Err(GitError::refusal(vec![], message)), "{bad:?}");
        assert_eq!(git.sparse_list(dir).unwrap(), [PathBuf::from("m")]);
    }
    git.sparse_set(dir, &["z".into(), "a".into(), "z".into()]).unwrap();
    assert_eq!(git.sparse_list(dir).unwrap(), [PathBuf::from("a"), PathBuf::from("z")]);
    for (paths, listed) in [
        (["b", "a//b"], &["a/b", "b"][..]), (["b", "./a"], &["a", "b"]), (["b", "a/.."], &["b"]),
    ] {
        git.sparse_set(dir, &paths.map(String::from)).unwrap();
        assert_eq!(git.sparse_list(dir).unwrap(), listed.iter().map(PathBuf::from).collect::<Vec<_>>(), "{paths:?}");
    }
    for (bad, stderr) in [
        ("../a", "fatal: could not normalize path ../a"),
        ("/a", "fatal: specify directories rather than patterns (no leading slash)"),
        ("!a", "fatal: specify directories rather than patterns.  If your directory starts with a '!', pass --skip-checks"),
        ("a*b", "fatal: specify directories rather than patterns.  If your directory really has any of '*?[]\\' in it, \
            pass --skip-checks"),
    ] {
        assert_eq!(git.sparse_set(dir, &["a".into(), bad.into()]), Err(GitError {
            args: ["sparse-checkout", "set", "--cone", "--", "a", bad].map(String::from).into(),
            code: Some(128), stderr: stderr.into(),
        }), "{bad:?}");
        assert_eq!(git.sparse_list(dir).unwrap(), [PathBuf::from("b")], "{bad:?}");
    }

    let (git, _, dir, _) = TestFiles::sparse_worktree();
    git.worktree_fill(&dir).unwrap();
    git.sparse_set(&dir, &["src".into()]).unwrap();
    for (paths, stderr) in [
        (["other", "src/a"], "fatal: 'src/a' is not a directory; to treat it as a directory anyway, rerun with --skip-checks"),
        (["top", "../a"], "fatal: 'top' is not a directory; to treat it as a directory anyway, rerun with --skip-checks"),
        (["/x", "top"], "fatal: specify directories rather than patterns (no leading slash)"),
    ] {
        assert_eq!(git.sparse_set(&dir, &paths.map(String::from)), Err(GitError {
            args: ["sparse-checkout", "set", "--cone", "--", paths[0], paths[1]].map(String::from).into(),
            code: Some(128), stderr: stderr.into(),
        }), "{paths:?}");
        assert_eq!(git.sparse_list(&dir).unwrap(), [PathBuf::from("src")], "{paths:?}");
    }
    let (git, _, dir, _) = TestFiles::sparse_worktree();
    assert_eq!(git.sparse_set(&dir, &["top".into()]), Ok(()));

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
