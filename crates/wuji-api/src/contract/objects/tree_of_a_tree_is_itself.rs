use crate::contract::tree;
use crate::GitObjects;

pub fn tree_of_a_tree_is_itself<G, K>(make: impl Fn() -> (G, K))
where
    G: GitObjects,
{
    let (g, _keep) = make();
    let t = tree(&g, &[("a", b"one")]);
    assert_eq!(g.tree_of(&t).unwrap(), t);
}
