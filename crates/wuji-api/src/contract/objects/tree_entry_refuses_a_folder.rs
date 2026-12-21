use crate::contract::tree;
use crate::GitObjects;
use std::path::Path;

pub fn tree_entry_refuses_a_folder<G, K>(make: impl Fn() -> (G, K))
where
    G: GitObjects,
{
    let (g, _keep) = make();
    let t = tree(&g, &[("dir/a", b"text")]);
    assert!(g.tree_entry(&t, Path::new("dir")).is_err());
}
