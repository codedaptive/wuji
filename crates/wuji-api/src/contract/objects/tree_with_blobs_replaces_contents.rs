use crate::contract::tree;
use crate::GitObjects;

pub fn tree_with_blobs_replaces_contents<G, K>(make: impl Fn() -> (G, K))
where
    G: GitObjects,
{
    let (g, _keep) = make();
    let t = tree(&g, &[("a", b"old"), ("keep", b"same")]);
    let blob = g.write_blob(b"new").unwrap();
    assert_eq!(g.tree_with_blobs(&t, &[("a".into(), blob)]).unwrap(),
        tree(&g, &[("a", b"new"), ("keep", b"same")]));
}
