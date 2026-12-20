use crate::contract::tree;
use crate::GitObjects;

pub fn tree_with_blobs_no_paths_is_the_base_tree<G, K>(make: impl Fn() -> (G, K))
where
    G: GitObjects,
{
    let (g, _keep) = make();
    let t = tree(&g, &[("a", b"one")]);
    assert_eq!(g.tree_with_blobs(&t, &[]).unwrap(), t);
}
