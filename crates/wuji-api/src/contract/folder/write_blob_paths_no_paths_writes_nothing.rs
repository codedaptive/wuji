use crate::contract::tree;
use crate::{GitFolder, GitObjects, GitRepo};

pub fn write_blob_paths_no_paths_writes_nothing<G, K, W>(make: impl Fn() -> (G, K, W))
where
    G: GitFolder + GitRepo + GitObjects,
    W: Fn(&str, &[u8]),
{
    let (g, _keep, write) = make();
    let index = tree(&g, &[("a", b"staged")]);
    g.set_index(g.repo(), &index).unwrap();
    write("a", b"local");
    let source = tree(&g, &[("a", b"replacement")]);

    assert_eq!(g.write_blob_paths(g.repo(), &source, &[]), Ok(()));
    assert_eq!(g.index_tree(g.repo()).unwrap(), index);
    assert_eq!(g.snapshot_tree_excluding(&index, &[]).unwrap(), tree(&g, &[("a", b"local")]));
}
