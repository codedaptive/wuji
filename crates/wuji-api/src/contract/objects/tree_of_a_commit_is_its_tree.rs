use crate::contract::tree;
use crate::GitObjects;

pub fn tree_of_a_commit_is_its_tree<G, K>(make: impl Fn() -> (G, K))
where
    G: GitObjects,
{
    let (g, _keep) = make();
    let t = tree(&g, &[("a", b"one")]);
    let id = g.commit_tree(&t, &[], "root", None, None).unwrap();
    assert_eq!(g.tree_of(&id).unwrap(), t);
}
