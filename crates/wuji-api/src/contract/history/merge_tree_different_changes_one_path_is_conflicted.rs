use crate::contract::branch_pair;
use crate::{GitHistory, GitObjects};
use std::path::PathBuf;
use wuji_types::MergeTreeOutcome;

pub fn merge_tree_different_changes_one_path_is_conflicted<G, K>(make: impl Fn() -> (G, K))
where
    G: GitHistory + GitObjects,
{
    let (g, _keep) = make();
    let (base, left, right) = branch_pair(&g, &[("a", b"right\n")]);
    let result = g.merge_tree(&left, Some(&base), &left, &right).unwrap();
    let MergeTreeOutcome::Conflicted { files, tree } = result else { panic!("expected conflict") };
    assert_eq!(files, [PathBuf::from("a")]);
    assert_eq!(g.tree_of(&tree).unwrap(), tree);
}
