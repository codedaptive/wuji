use crate::contract::{checkout, commit, create_ref, tree};
use crate::{GitFolder, GitObjects, GitRefs, GitRepo};
use std::path::{Path, PathBuf};
use wuji_types::{FolderMoveOutcome, StatusPaths};

pub fn folder_methods_answer_through_a_symlinked_parent<G, K, W>(
    make: impl Fn() -> (G, K, W),
    link: impl Fn(&K, &Path, &Path),
) where
    G: GitFolder + GitRepo + GitObjects + GitRefs,
    W: Fn(&str, &[u8]),
{
    let (g, keep, write) = make();
    let id = checkout(&g);
    let base = tree(&g, &[("a", b"base\n")]);
    let staged = tree(&g, &[("a", b"staged\n")]);
    let files: [(&str, &[u8]); 4] =
        [("a", b"base\n"), ("one/x", b"x\n"), ("three/z", b"z\n"), ("two/y", b"y\n")];
    let wide = tree(&g, &files);
    let next = commit(&g, &files, std::slice::from_ref(&id), "next\n");
    create_ref(&g, "refs/heads/other", &next);
    let path = g.repo().join("linked");
    g.worktree_add(&path, &id, Some("topic")).unwrap();
    let door = g.repo().join("door");
    link(&keep, g.repo(), &door);
    let via = door.join("linked");
    let clean = StatusPaths::default();

    g.worktree_fill(&via).expect("worktree_fill");
    assert_eq!(g.status_paths(&path).unwrap(), clean, "worktree_fill");
    assert_eq!(g.index_tree(&via).expect("index_tree"), base, "index_tree");

    g.set_index(&via, &staged).expect("set_index");
    assert_eq!(g.index_tree(&path).unwrap(), staged, "set_index");

    write("linked/a", b"edit");
    assert_eq!(g.status_paths(&via).expect("status_paths"), StatusPaths {
        changed: vec!["a".into()], untracked: vec![], conflicted: vec![],
    }, "status_paths");

    g.write_blob_paths(&via, &id, &["a".into()]).expect("write_blob_paths");
    assert_eq!(g.index_tree(&path).unwrap(), base, "write_blob_paths");
    assert_eq!(g.status_paths(&path).unwrap(), clean, "write_blob_paths");

    assert_eq!(
        g.folder_move_with_receipts(&via, &id, &next, &|_| false).expect("folder_move_with_receipts"),
        FolderMoveOutcome::Moved, "folder_move_with_receipts",
    );
    assert_eq!(g.index_tree(&path).unwrap(), wide, "folder_move_with_receipts");

    g.put_on_branch(&via, "refs/heads/other", None).expect("put_on_branch");
    assert_eq!(g.head(&path).unwrap(), (Some("refs/heads/other".into()), Some(next)), "put_on_branch");
    assert_eq!(g.status_paths(&path).unwrap(), clean, "folder_move_with_receipts, put_on_branch");

    assert!(!g.is_sparse(&via).expect("is_sparse"), "is_sparse before sparse_set");
    g.sparse_set(&via, &["one".into()]).expect("sparse_set");
    assert_eq!(g.sparse_list(&path).unwrap(), [PathBuf::from("one")], "sparse_set");
    assert_eq!(g.sparse_list(&via).expect("sparse_list"), [PathBuf::from("one")], "sparse_list");
    assert!(g.is_sparse(&via).expect("is_sparse"), "is_sparse after sparse_set");

    g.sparse_add(&via, &["two".into()]).expect("sparse_add");
    assert_eq!(g.sparse_list(&path).unwrap(), [PathBuf::from("one"), "two".into()], "sparse_add");
    assert!(g.is_sparse(&path).unwrap(), "sparse_add");

    g.sparse_off(&via).expect("sparse_off");
    assert!(!g.is_sparse(&path).unwrap(), "sparse_off");
    assert_eq!(g.status_paths(&path).unwrap(), clean, "sparse_off");

    assert!(g.nested_pins(&via).expect("nested_pins").is_empty(), "nested_pins");

    g.worktree_remove(&via, false).expect("worktree_remove");
    assert!(g.worktree_list().unwrap().iter().all(|copy| copy.path != path), "worktree_remove");
}
