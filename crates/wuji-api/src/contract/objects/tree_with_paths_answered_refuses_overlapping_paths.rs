use crate::contract::tree;
use crate::GitObjects;
use wuji_types::{TreeWithPathsAnswerError, TreeWithPathsRefusal};

pub fn tree_with_paths_answered_refuses_overlapping_paths<G, K>(make: impl Fn() -> (G, K))
where
    G: GitObjects,
{
    let (g, _keep) = make();
    let t = tree(&g, &[("a", b"one")]);
    let err = g.tree_with_paths_answered(&t, &t, &["dir".into(), "dir/a".into()]).unwrap_err();
    assert_eq!(err, TreeWithPathsAnswerError::Refused(TreeWithPathsRefusal::Overlap {
        folder: "dir".into(), inner: "dir/a".into(),
    }));
}
