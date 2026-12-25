// codechi:test zut
use crate::{test_files::TestFiles, GitMemory};
use wuji_api::{FileSystem, GitFolder, GitObjects, GitRepo};
use wuji_types::{FsEntryKind, GitError, TreeEntryKind::{ExecutableFile, Link}};

#[test]
fn sparse_off() {
    let (git, _) = TestFiles::repo();
    let dir = git.repo();
    git.sparse_set(dir, &["x".into()]).unwrap();
    git.sparse_off(dir).unwrap();
    assert!(!git.is_sparse(dir).unwrap());

    let bytes = |text: &str| Some(text.as_bytes().to_vec());
    for (case, fill, paths, edit, expected) in [
        ("sparse", true, vec!["src".to_string()], true,
            [bytes("top\n"), bytes("edited\n"), None, bytes("b\n"), bytes("d\n")]),
        ("no_index", false, vec![], false,
            [bytes("top\n"), bytes("a\n"), bytes("c\n"), bytes("b\n"), bytes("d\n")]),
        ("whole", true, vec![], true,
            [bytes("top\n"), bytes("edited\n"), None, bytes("b\n"), bytes("d\n")]),
    ] {
        let (git, files, dir, tree) = TestFiles::sparse_worktree();
        if fill {
            git.worktree_fill(&dir).unwrap();
        }
        if !paths.is_empty() {
            git.sparse_set(&dir, &paths).unwrap();
        }
        if edit {
            files.write_whole(&dir.join("src/a"), b"edited\n").unwrap();
            assert!(files.remove_file(&dir.join("src/deep/c")).unwrap(), "{case}");
        }
        git.sparse_off(&dir).unwrap();
        let disk = ["top", "src/a", "src/deep/c", "src2/b", "other/d"]
            .map(|name| files.read(&dir.join(name)).unwrap());
        assert_eq!(disk, expected, "{case}");
        assert_eq!(git.index_tree(&dir).unwrap(), tree, "{case}");
        assert!(!git.is_sparse(&dir).unwrap(), "{case}");
    }

    let (git, files, dir, _) = TestFiles::sparse_worktree();
    let target = git.write_blob(b"target").unwrap();
    let tree = git.tree_of_entries(&[
        ("bin/run".into(), ExecutableFile, git.write_blob(b"run").unwrap()),
        ("bin/link".into(), Link, target.clone()),
        ("bin/edited".into(), Link, target),
    ]).unwrap();
    git.set_index(&dir, &tree).unwrap();
    git.sparse_set(&dir, &["src".into()]).unwrap();
    assert_eq!(files.read(&dir.join("bin/run")).unwrap(), None);
    assert_eq!(files.entry(&dir.join("bin/link")).unwrap(), None);
    files.write_link(&dir.join("bin/edited"), b"missing").unwrap();
    git.sparse_off(&dir).unwrap();
    assert!(files.runnable(&dir.join("bin/run")));
    for (path, expected) in [("bin/link", "target"), ("bin/edited", "missing")] {
        let entry = files.entry(&dir.join(path)).unwrap().unwrap();
        assert_eq!(entry.kind, FsEntryKind::Link, "{path}");
        assert_eq!(entry.target, Some(expected.into()), "{path}");
    }

    let bare = GitMemory::new(git.repo());
    assert_eq!(bare.sparse_off(bare.repo()).unwrap_err(),
        GitError::refusal(vec![], "git-memory holds no files: sparse_off needs a FileSystem"));
}
