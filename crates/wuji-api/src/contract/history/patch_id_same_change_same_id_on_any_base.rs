use crate::contract::{branch_pair, tree};
use crate::{GitHistory, GitObjects};

pub fn patch_id_same_change_same_id_on_any_base<G, K>(make: impl Fn() -> (G, K))
where
    G: GitHistory + GitObjects,
{
    let (g, _keep) = make();
    let (_base, left, right) = branch_pair(&g, &[("a", b"base\n"), ("b", b"right\n")]);
    let tip = g.commit_tree(&tree(&g, &[("a", b"left\n"), ("b", b"right\n")]), &[right], "other", None, None).unwrap();
    let patch = g.patch_id(&left).unwrap();
    assert!(patch.is_some());
    assert_eq!(g.patch_id(&tip).unwrap(), patch);
}
