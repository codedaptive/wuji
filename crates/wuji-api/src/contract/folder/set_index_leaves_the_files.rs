use crate::contract::tree;
use crate::{GitFolder, GitObjects, GitRepo};

pub fn set_index_leaves_the_files<G, K, W>(make: impl Fn() -> (G, K, W))
where
    G: GitFolder + GitRepo + GitObjects,
    W: Fn(&str, &[u8]),
{
    let (g, _keep, write) = make();
    let t = tree(&g, &[("a", b"one")]);
    write("a", b"local");
    g.set_index(g.repo(), &t).unwrap();
    assert_eq!(g.index_tree(g.repo()).unwrap(), t);
    assert_eq!(g.snapshot_tree_excluding(&t, &[]).unwrap(), tree(&g, &[("a", b"local")]));
}
