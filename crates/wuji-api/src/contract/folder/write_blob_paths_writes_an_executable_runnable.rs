use crate::contract::checkout;
use crate::{GitFolder, GitObjects, GitRefs, GitRepo};
use std::path::Path;
use wuji_types::TreeEntryKind::{self, ExecutableFile};
use wuji_types::Oid;

pub fn write_blob_paths_writes_an_executable_runnable<G, K, W>(
    make: impl Fn() -> (G, K, W),
    typed: impl Fn(&G, &[(&str, TreeEntryKind, &[u8])]) -> Oid,
    runnable: impl Fn(&K, &Path) -> bool,
) where
    G: GitFolder + GitRepo + GitObjects + GitRefs,
    W: Fn(&str, &[u8]),
{
    let (g, keep, _write) = make();
    checkout(&g);
    let tree = typed(&g, &[("a", ExecutableFile, b"one")]);
    g.write_blob_paths(g.repo(), &tree, &["a".into()]).unwrap();
    assert_eq!(g.index_tree(g.repo()).unwrap(), tree);
    assert!(runnable(&keep, &g.repo().join("a")));
}
