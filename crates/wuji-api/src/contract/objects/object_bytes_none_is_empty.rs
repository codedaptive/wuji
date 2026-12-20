use crate::GitObjects;

pub fn object_bytes_none_is_empty<G, K>(make: impl Fn() -> (G, K))
where
    G: GitObjects,
{
    let (g, _keep) = make();
    assert!(g.object_bytes(&[]).unwrap().is_empty());
}
