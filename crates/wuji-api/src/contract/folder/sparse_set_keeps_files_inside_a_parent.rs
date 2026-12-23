use crate::contract::{commit, create_ref, tree};
use crate::{GitFolder, GitObjects, GitRefs, GitRepo};
use wuji_types::StatusPaths;

pub fn sparse_set_keeps_files_inside_a_parent<G, K, W>(make: impl Fn() -> (G, K, W))
where
    G: GitFolder + GitRepo + GitObjects + GitRefs,
    W: Fn(&str, &[u8]),
{
    let (g, _keep, write) = make();
    let id = commit(&g, &[
        ("top", b"top\n"), ("src/a", b"a\n"), ("src/deep/c", b"c\n"), ("other/d", b"d\n"),
    ], &[], "base\n");
    create_ref(&g, "refs/heads/main", &id);
    g.write_blob_paths(g.repo(), &id, &[
        "top".into(), "src/a".into(), "src/deep/c".into(), "other/d".into(),
    ]).unwrap();
    g.sparse_set(g.repo(), &["src/deep".into()]).unwrap();
    assert_eq!(g.status_paths(g.repo()).unwrap(), StatusPaths::default());
    assert_eq!(g.snapshot_tree_excluding(&tree(&g, &[]), &[]).unwrap(), tree(&g, &[
        ("top", b"top\n"), ("src/a", b"a\n"), ("src/deep/c", b"c\n"),
    ]));
    write("other/d", b"edit");
    assert_eq!(g.status_paths(g.repo()).unwrap().changed, vec![std::path::PathBuf::from("other/d")]);
}
