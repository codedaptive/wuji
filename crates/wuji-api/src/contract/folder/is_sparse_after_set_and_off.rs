use crate::contract::checkout;
use crate::{GitFolder, GitObjects, GitRefs, GitRepo};

pub fn is_sparse_after_set_and_off<G, K, W>(make: impl Fn() -> (G, K, W))
where
    G: GitFolder + GitRepo + GitObjects + GitRefs,
    W: Fn(&str, &[u8]),
{
    let (g, _keep, _write) = make();
    checkout(&g);
    g.sparse_set(g.repo(), &["one".into()]).unwrap();
    assert!(g.is_sparse(g.repo()).unwrap());
    g.sparse_off(g.repo()).unwrap();
    assert!(!g.is_sparse(g.repo()).unwrap());
}
