use crate::contract::checkout;
use crate::{GitFolder, GitObjects, GitRefs, GitRepo};
use std::path::PathBuf;

pub fn sparse_add_adds_a_path<G, K, W>(make: impl Fn() -> (G, K, W))
where
    G: GitFolder + GitRepo + GitObjects + GitRefs,
    W: Fn(&str, &[u8]),
{
    let (g, _keep, _write) = make();
    checkout(&g);
    g.sparse_set(g.repo(), &["one".into()]).unwrap();
    g.sparse_add(g.repo(), &["two".into()]).unwrap();
    assert_eq!(g.sparse_list(g.repo()).unwrap(), [PathBuf::from("one"), "two".into()]);
}
