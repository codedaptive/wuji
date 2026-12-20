use crate::contract::tree;
use crate::GitObjects;

pub fn tree_with_paths_answered_takes_paths_from_from<G, K>(make: impl Fn() -> (G, K))
where
    G: GitObjects,
{
    let (g, _keep) = make();
    let base = tree(&g, &[("a", b"old"), ("b", b"keep"), ("c", b"remove")]);
    let from = tree(&g, &[("a", b"new"), ("b", b"ignore")]);
    assert_eq!(g.tree_with_paths_answered(&base, &from, &["a".into(), "c".into()]).unwrap(),
        tree(&g, &[("a", b"new"), ("b", b"keep")]));
}
