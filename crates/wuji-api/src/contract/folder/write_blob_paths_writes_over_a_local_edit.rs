use crate::contract::{checkout, tree};
use crate::{GitFolder, GitObjects, GitRefs, GitRepo};

pub fn write_blob_paths_writes_over_a_local_edit<G, K, W>(make: impl Fn() -> (G, K, W))
where
    G: GitFolder + GitRepo + GitObjects + GitRefs,
    W: Fn(&str, &[u8]),
{
    let (g, _keep, write) = make();
    checkout(&g);
    let t = tree(&g, &[("a", b"one")]);
    write("a", b"local");
    g.write_blob_paths(g.repo(), &t, &["a".into()]).unwrap();
    assert_eq!(g.index_tree(g.repo()).unwrap(), t);
    assert_eq!(g.snapshot_tree_excluding(&t, &[]).unwrap(), t);
}
