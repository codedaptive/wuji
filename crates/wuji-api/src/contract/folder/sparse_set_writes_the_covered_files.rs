use crate::contract::{create_ref, tree};
use crate::{GitFolder, GitObjects, GitRefs, GitRepo};
use std::path::PathBuf;
use wuji_types::StatusPaths;

pub fn sparse_set_writes_the_covered_files<G, K, W>(make: impl Fn() -> (G, K, W))
where
    G: GitFolder + GitRepo + GitObjects + GitRefs,
    W: Fn(&str, &[u8]),
{
    let (g, _keep, _write) = make();
    let tree = tree(&g, &[("top", b"top\n"), ("src/a", b"a\n"), ("src2/b", b"b\n")]);
    let id = g.commit_tree(&tree, &[], "base\n", None, None).unwrap();
    create_ref(&g, "refs/heads/main", &id);
    let path = g.repo().join("linked");
    g.worktree_add(&path, &id, Some("topic")).unwrap();
    g.sparse_set(&path, &["src".into()]).unwrap();
    assert_eq!(g.index_tree(&path).unwrap(), tree);
    assert_eq!(g.status_paths(&path).unwrap(), StatusPaths::default());
    g.sparse_add(&path, &["src2".into()]).unwrap();
    assert_eq!(g.status_paths(&path).unwrap(), StatusPaths::default());
    assert_eq!(g.sparse_list(&path).unwrap(), [PathBuf::from("src"), PathBuf::from("src2")]);
    g.worktree_remove(&path, false).unwrap();
}
