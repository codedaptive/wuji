use crate::{GitFolder, GitRepo};

pub fn nested_pins_none_is_empty<G, K, W>(make: impl Fn() -> (G, K, W))
where
    G: GitFolder + GitRepo,
    W: Fn(&str, &[u8]),
{
    let (g, _keep, _write) = make();
    assert!(g.nested_pins(g.repo()).unwrap().is_empty());
}
