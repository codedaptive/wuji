use crate::contract::tree;
use crate::{GitFolder, GitObjects, GitRepo};

pub fn write_blob_paths_refuses_no_paths<G, K, W>(make: impl Fn() -> (G, K, W))
where
    G: GitFolder + GitRepo + GitObjects,
    W: Fn(&str, &[u8]),
{
    let (g, _keep, _write) = make();
    let t = tree(&g, &[("a", b"one")]);
    assert_eq!(g.write_blob_paths(g.repo(), &t, &[]).unwrap_err().code, None);
}
