use crate::contract::{commit, create_ref, tree};
use crate::{GitFolder, GitObjects, GitRefs, GitRepo};
use std::path::PathBuf;
use wuji_types::StatusPaths;

pub fn sparse_set_normalizes_the_paths<G, K, W>(make: impl Fn() -> (G, K, W))
where
    G: GitFolder + GitRepo + GitObjects + GitRefs,
    W: Fn(&str, &[u8]),
{
    let (g, _keep, _write) = make();
    let id = commit(&g, &[
        ("top", b"top\n"), ("a/b/x", b"x\n"), ("c/y", b"y\n"), ("other/d", b"d\n"),
    ], &[], "base\n");
    create_ref(&g, "refs/heads/main", &id);
    g.write_blob_paths(g.repo(), &id, &["top".into(), "a/b/x".into(), "c/y".into(), "other/d".into()]).unwrap();
    g.sparse_set(g.repo(), &["other/..".into(), "./c".into(), "a//b".into()]).unwrap();
    assert_eq!(g.sparse_list(g.repo()).unwrap(), [PathBuf::from("a/b"), "c".into()]);
    assert_eq!(g.status_paths(g.repo()).unwrap(), StatusPaths::default());
    assert_eq!(g.snapshot_tree_excluding(&tree(&g, &[]), &[]).unwrap(), tree(&g, &[
        ("top", b"top\n"), ("a/b/x", b"x\n"), ("c/y", b"y\n"),
    ]));
    g.sparse_add(g.repo(), &["c/../other/".into()]).unwrap();
    assert_eq!(g.sparse_list(g.repo()).unwrap(), [PathBuf::from("a/b"), "c".into(), "other".into()]);
}
