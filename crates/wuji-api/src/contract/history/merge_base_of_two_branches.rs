use crate::contract::branch_pair;
use crate::{GitHistory, GitObjects};

pub fn merge_base_of_two_branches<G, K>(make: impl Fn() -> (G, K))
where
    G: GitHistory + GitObjects,
{
    let (g, _keep) = make();
    let (base, left, right) = branch_pair(&g, &[("a", b"base\n"), ("b", b"right\n")]);
    assert_eq!(g.merge_base(&left, &right).unwrap(), Some(base));
}
