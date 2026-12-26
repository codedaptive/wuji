// codechi:test zut
use crate::test_files::TestFiles;
use std::path::Path;
use wuji_types::StatusPaths;
use wuji_api::{FileSystem, GitFolder, GitObjects, GitRefs, GitRepo};

#[test]
fn worktree_add() {
    let (git, files) = TestFiles::repo();
    let blob = git.write_blob(b"body").unwrap();
    let tree = git.tree_of_files(&[("a".into(), blob.clone()), ("sub/b".into(), blob)]).unwrap();
    let commit = git.commit_tree(&tree, &[], "base", None, None).unwrap();
    files.create_dir_all(&git.repo().join("empty")).unwrap();
    for (name, branch, reference) in [
        ("linked", Some("topic"), Some("refs/heads/topic")), ("empty", None, None),
    ] {
        let path = git.repo().join(name);
        git.worktree_add(Path::new(name), &commit, branch).unwrap();
        assert_eq!(git.head(&path).unwrap(), (reference.map(String::from), Some(commit.clone())));
        assert_eq!(files.list(&path).unwrap(), Some(vec![]));
        assert_eq!(git.index_tree(&path).unwrap(), git.tree_of_files(&[]).unwrap());
        assert!(!git.is_sparse(&path).unwrap());
        assert_eq!(git.status_paths(&path).unwrap(), StatusPaths {
            changed: vec!["a".into(), "sub/b".into()], untracked: vec![], conflicted: vec![],
        });
    }
    assert_eq!(git.read_ref("refs/heads/topic").unwrap(), Some(commit.clone()));
    let root = git.repo();
    files.write_whole(&root.join("busy/a"), b"keep").unwrap();
    files.write_whole(&root.join("file"), b"keep").unwrap();
    let records = git.worktree_list().unwrap();
    let refs = git.list_refs("refs/").unwrap();
    let entries = files.list(root).unwrap();
    let shown = |name: &str| files.realpath_forgiving(&root.join(name)).display().to_string();
    for (name, id, branch, stderr) in [
        ("fresh", &commit, "topic", "branch already exists: topic"),
        ("fresh", &commit, "", "not a plain ref name: refs/heads/"),
        ("fresh", &commit, "-bad", "invalid branch: -bad"),
        ("fresh", &commit, "a\0b", "not a plain ref name: refs/heads/a\0b"),
        ("fresh", &commit, "a\nb", "not a plain ref name: refs/heads/a\nb"),
        ("fresh", &commit, "a\rb", "not a plain ref name: refs/heads/a\rb"),
        ("fresh", &commit, "bad..ref", "not a plain ref name: refs/heads/bad..ref"),
        ("busy", &commit, "new", &format!("{} already exists", shown("busy"))),
        ("file", &commit, "new", &format!("{} already exists", shown("file"))),
        ("linked", &commit, "new", &format!("already a worktree: {}", shown("linked"))),
        ("fresh", &tree, "new", &format!("not a commit: {tree}")),
    ] {
        let error = git.worktree_add(&root.join(name), id, Some(branch)).unwrap_err();
        assert_eq!(error.code, None, "{name} {branch:?}");
        assert_eq!(error.stderr, stderr, "{name} {branch:?}");
        assert_eq!(git.worktree_list().unwrap(), records);
        assert_eq!(git.list_refs("refs/").unwrap(), refs);
        assert_eq!(files.list(root).unwrap(), entries);
        assert_eq!(files.read(&root.join("busy/a")).unwrap(), Some(b"keep".to_vec()));
        assert_eq!(files.read(&root.join("file")).unwrap(), Some(b"keep".to_vec()));
    }
}
