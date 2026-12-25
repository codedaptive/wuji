use crate::{GitFolder, GitObjects, GitRepo};
use std::path::Path;
use wuji_types::TreeEntryKind::{self, ExecutableFile, File, Link};
use wuji_types::Oid;

pub fn snapshot_tree_excluding_keeps_executable_and_link_entries<G, K, W>(
    make: impl Fn() -> (G, K, W),
    typed: impl Fn(&G, &[(&str, TreeEntryKind, &[u8])]) -> Oid,
    place: impl Fn(&K, &Path, TreeEntryKind, &[u8]),
) where
    G: GitFolder + GitRepo + GitObjects,
    W: Fn(&str, &[u8]),
{
    let (g, keep, _write) = make();
    let entries = [("exec", ExecutableFile, b"x".as_slice()), ("file", File, b"f"), ("link", Link, b"target")];
    let base = typed(&g, &entries);
    for (path, kind, bytes) in entries {
        place(&keep, &g.repo().join(path), kind, bytes);
    }
    place(&keep, &g.repo().join("new-exec"), ExecutableFile, b"n");
    assert_eq!(g.snapshot_tree_excluding(&base, &[]).unwrap(), typed(&g, &[
        ("exec", ExecutableFile, b"x"), ("file", File, b"f"), ("link", Link, b"target"),
        ("new-exec", ExecutableFile, b"n"),
    ]));
}
