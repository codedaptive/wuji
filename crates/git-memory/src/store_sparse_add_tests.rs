// codechi:test zut
use std::path::PathBuf;
use crate::test_files::TestFiles;
use wuji_api::{FileSystem, GitFolder, GitRepo};
use wuji_types::{GitError, StatusPaths};

#[test]
fn sparse_add_files() {
    let (git, files, dir, tree) = TestFiles::sparse_worktree();
    git.worktree_fill(&dir).unwrap();
    git.sparse_set(&dir, &["src".into()]).unwrap();
    assert_eq!(files.list(&dir.join("src2")).unwrap(), None);
    git.sparse_add(&dir, &["src2".into()]).unwrap();
    let disk = || ["top", "src/a", "src/deep/c", "src2/b", "other/d"]
        .map(|name| files.read(&dir.join(name)).unwrap());
    let bytes = |text: &str| Some(text.as_bytes().to_vec());
    assert_eq!(disk(), [bytes("top\n"), bytes("a\n"), bytes("c\n"), bytes("b\n"), None]);
    assert_eq!(git.index_tree(&dir).unwrap(), tree);
    assert_eq!(git.sparse_list(&dir).unwrap(), [PathBuf::from("src"), PathBuf::from("src2")]);
    assert_eq!(git.status_paths(&dir).unwrap(), StatusPaths::default());
    git.sparse_set(&dir, &["other".into()]).unwrap();
    assert_eq!(disk(), [bytes("top\n"), None, None, None, bytes("d\n")]);
    for name in ["src", "src/deep", "src2"] {
        assert_eq!(files.list(&dir.join(name)).unwrap(), None, "{name}");
    }
    assert_eq!(git.index_tree(&dir).unwrap(), tree);
    assert_eq!(git.sparse_list(&dir).unwrap(), [PathBuf::from("other")]);
    assert_eq!(git.status_paths(&dir).unwrap(), StatusPaths::default());
}

#[test]
fn sparse_add_zero_head() {
    for (indexed, expected) in [(true, Some("a\n")), (false, None)] {
        let (git, files, dir, _) = TestFiles::sparse_worktree();
        if indexed {
            git.sparse_set(&dir, &["src2".into()]).unwrap();
            git.zero_head(&dir).unwrap();
        } else {
            git.zero_head(&dir).unwrap();
            git.sparse_set(&dir, &["src2".into()]).unwrap_err();
        }
        assert_eq!(git.sparse_add(&dir, &["src".into(), "src2".into()]), Ok(()), "indexed: {indexed}");
        assert_eq!(git.sparse_list(&dir).unwrap(), [PathBuf::from("src"), PathBuf::from("src2")]);
        assert_eq!(files.read(&dir.join("src/a")).unwrap().as_deref(), expected.map(str::as_bytes));
    }
}

#[test]
fn sparse_add() {
    let (git, _) = TestFiles::repo();
    let dir = git.repo();
    assert_eq!(git.sparse_add(dir, &["m".into(), "a".into()]).unwrap_err(), GitError {
        args: ["sparse-checkout", "add", "--", "m", "a"].map(String::from).into(),
        code: Some(128), stderr: "fatal: no sparse-checkout to add to".into(),
    });
    assert!(!git.is_sparse(dir).unwrap());
    let bad_path = git.sparse_add(dir, &["a//b".into()]).unwrap_err();
    assert_eq!((bad_path.code, bad_path.stderr.as_str()), (None, "invalid path: a//b"));
    assert!(!git.is_sparse(dir).unwrap());
    git.sparse_set(dir, &["m".into()]).unwrap();
    for bad in ["", "a/..", "a//b"] {
        assert_eq!(git.sparse_add(dir, &["b".into(), bad.into()]).unwrap_err().code, None);
        assert_eq!(git.sparse_list(dir).unwrap(), [PathBuf::from("m")]);
    }
    git.sparse_add(dir, &["z".into(), "a".into(), "z".into()]).unwrap();
    assert_eq!(git.sparse_list(dir).unwrap(), [PathBuf::from("a"), PathBuf::from("m"), PathBuf::from("z")]);
}
