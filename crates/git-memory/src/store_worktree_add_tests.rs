// codechi:test zut
use crate::test_files::TestFiles;
use std::path::Path;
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
        assert_eq!(git.index_tree(&path).unwrap(), tree);
        assert!(!git.is_sparse(&path).unwrap());
        for file in ["a", "sub/b"] {
            assert_eq!(files.read(&path.join(file)).unwrap(), Some(b"body".to_vec()));
        }
    }
    assert_eq!(git.read_ref("refs/heads/topic").unwrap(), Some(commit.clone()));
    let root = git.repo();
    files.write_whole(&root.join("busy/a"), b"keep").unwrap();
    files.write_whole(&root.join("file"), b"keep").unwrap();
    let records = git.worktree_list().unwrap();
    let refs = git.list_refs("refs/").unwrap();
    let entries = files.list(root).unwrap();
    for (name, id, branch) in [
        ("fresh", &commit, "topic"), ("fresh", &commit, ""), ("fresh", &commit, "-bad"),
        ("fresh", &commit, "a\0b"), ("fresh", &commit, "a\nb"), ("fresh", &commit, "a\rb"),
        ("fresh", &commit, "bad..ref"), ("busy", &commit, "new"), ("file", &commit, "new"),
        ("linked", &commit, "new"), ("fresh", &tree, "new"),
    ] {
        let path = root.join(name);
        let error = git.worktree_add(&path, id, Some(branch)).unwrap_err();
        assert_eq!(error.code, None, "{name} {branch:?}");
        match name {
            "linked" => assert_eq!(error.stderr, format!("already a worktree: {}", path.display())),
            "busy" | "file" => assert_eq!(error.stderr, format!("{} already exists", path.display())),
            _ if id == &tree => assert_eq!(error.stderr, format!("not a commit: {tree}")),
            _ => {}
        }
        assert_eq!(git.worktree_list().unwrap(), records);
        assert_eq!(git.list_refs("refs/").unwrap(), refs);
        assert_eq!(files.list(root).unwrap(), entries);
        assert_eq!(files.read(&root.join("busy/a")).unwrap(), Some(b"keep".to_vec()));
        assert_eq!(files.read(&root.join("file")).unwrap(), Some(b"keep".to_vec()));
    }
}
