use crate::contract::branch_pair;
use crate::{GitHistory, GitObjects};
use wuji_types::MergeTreeOutcome;

pub fn merge_tree_same_change_both_sides_is_clean<G, K>(make: impl Fn() -> (G, K))
where
    G: GitHistory + GitObjects,
{
    let (g, _keep) = make();
    let (_base, left, right) = branch_pair(&g, &[("a", b"left\n")]);
    assert_eq!(g.merge_tree(&left, None, &left, &right).unwrap(),
        MergeTreeOutcome::Clean(g.tree_of(&left).unwrap()));
}
