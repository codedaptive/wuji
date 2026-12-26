use crate::contract::tree;
use crate::GitObjects;
use std::path::Path;

pub fn tree_entry_typed_under_a_file_is_none<G, K>(make: impl Fn() -> (G, K))
where
    G: GitObjects,
{
    let (g, _keep) = make();
    let t = tree(&g, &[("a", b"one")]);
    assert_eq!(g.tree_entry_typed(&t, Path::new("a/b")), Ok(None));
}
