// codechi:test rit
use wuji_api::GitFolder;
use crate::fixture::{commit, repo, set_ref, tree};
use std::fs;
use wuji_types::StatusPaths;

#[test]
fn sparse_set_with_no_paths_keeps_the_top_level_files() {
    let r = repo();
    let tree = tree(&r.git, &[
        ("Cargo.toml", b"[workspace]\n"),
        ("README", b"read me\n"),
        ("kit/zone/a", b"a\n"),
        ("kit/dependency/b", b"b\n"),
    ]);
    let base = commit(&r.git, &tree, &[], "base\n");
    set_ref(&r.git, "refs/heads/main", &base);
    let linked = r.path.join("linked");
    r.git.worktree_add(&linked, &base, Some("topic")).unwrap();
    r.git.worktree_fill(&linked).unwrap();

    r.git.sparse_set(&linked, &[]).unwrap();

    assert_eq!(fs::read(linked.join("Cargo.toml")).unwrap(), b"[workspace]\n");
    assert_eq!(fs::read(linked.join("README")).unwrap(), b"read me\n");
    assert!(!linked.join("kit/zone/a").try_exists().unwrap());
    assert!(!linked.join("kit/dependency/b").try_exists().unwrap());
    assert!(r.git.sparse_list(&linked).unwrap().is_empty());
    assert!(r.git.is_sparse(&linked).unwrap());
    assert_eq!(r.git.status_paths(&linked).unwrap(), StatusPaths {
        changed: vec![], untracked: vec![], conflicted: vec![],
    });
}
