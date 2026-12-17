use crate::contract::tree;
use crate::GitObjects;
use std::path::Path;

pub fn tree_entry_gives_a_files_blob<G, K>(make: impl Fn() -> (G, K))
where
    G: GitObjects,
{
    let (g, _keep) = make();
    let t = tree(&g, &[("a", b"one")]);
    assert_eq!(g.tree_entry(&t, Path::new("a")).unwrap(), Some(g.write_blob(b"one").unwrap()));
}
