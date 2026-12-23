use crate::contract::{create_ref, tree};
use crate::{GitFolder, GitObjects, GitRefs, GitRepo};
use wuji_types::StatusPaths;

pub fn sparse_off_writes_the_whole_tree<G, K, W>(make: impl Fn() -> (G, K, W))
where
    G: GitFolder + GitRepo + GitObjects + GitRefs,
    W: Fn(&str, &[u8]),
{
    let (g, _keep, write) = make();
    let tree = tree(&g, &[("top", b"top\n"), ("src/a", b"a\n"), ("other/d", b"d\n")]);
    let id = g.commit_tree(&tree, &[], "base\n", None, None).unwrap();
    create_ref(&g, "refs/heads/main", &id);
    let path = g.repo().join("linked");
    g.worktree_add(&path, &id, Some("topic")).unwrap();
    g.sparse_set(&path, &["src".into()]).unwrap();
    write("linked/src/a", b"edit");
    g.sparse_off(&path).unwrap();
    assert!(!g.is_sparse(&path).unwrap());
    assert_eq!(g.index_tree(&path).unwrap(), tree);
    assert_eq!(g.status_paths(&path).unwrap(), StatusPaths {
        changed: vec!["src/a".into()], untracked: vec![], conflicted: vec![],
    });
    g.worktree_remove(&path, true).unwrap();
}
