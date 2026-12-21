use crate::contract::{branch_pair, tree};
use crate::{GitHistory, GitObjects};
use wuji_types::MergeTreeOutcome;

pub fn merge_tree_different_paths_is_clean<G, K>(make: impl Fn() -> (G, K))
where
    G: GitHistory + GitObjects,
{
    let (g, _keep) = make();
    let (base, left, right) = branch_pair(&g, &[("a", b"base\n"), ("b", b"right\n")]);
    assert_eq!(g.merge_tree(&left, Some(&base), &left, &right).unwrap(),
        MergeTreeOutcome::Clean(tree(&g, &[("a", b"left\n"), ("b", b"right\n")])));
}
