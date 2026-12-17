use crate::contract::commit;
use crate::GitObjects;
use std::path::Path;

pub fn tree_entry_gives_a_files_blob<G, K>(make: impl Fn() -> (G, K))
where
    G: GitObjects,
{
    let (g, _keep) = make();
    let id = commit(&g, &[("a", b"one")], &[], "root");
    assert_eq!(g.tree_entry(&id, Path::new("a")).unwrap(), Some(g.write_blob(b"one").unwrap()));
}
