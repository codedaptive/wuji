use crate::contract::tree;
use crate::GitObjects;
use wuji_types::GitError;

pub fn tree_with_blobs_refuses_a_path_the_base_lacks<G, K>(make: impl Fn() -> (G, K))
where
    G: GitObjects,
{
    let (g, _keep) = make();
    let t = tree(&g, &[("a", b"one")]);
    let blob = g.write_blob(b"new").unwrap();
    assert_eq!(g.tree_with_blobs(&t, &[("b".into(), blob)]).unwrap_err(), GitError::refusal(vec![], "b: absent from the base tree"));
}
