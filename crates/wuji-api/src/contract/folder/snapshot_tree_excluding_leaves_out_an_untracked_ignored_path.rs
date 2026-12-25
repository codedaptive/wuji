use crate::contract::tree;
use crate::{GitFolder, GitObjects, GitRepo};
use std::path::Path;

pub fn snapshot_tree_excluding_leaves_out_an_untracked_ignored_path<G, K, W>(
    make: impl Fn() -> (G, K, W),
    ignore: impl Fn(&G, &Path, &str),
) where
    G: GitFolder + GitRepo + GitObjects,
    W: Fn(&str, &[u8]),
{
    let (g, _keep, write) = make();
    let base = tree(&g, &[("kit/tracked", b"t")]);
    for (path, bytes) in [("keep", b"k"), ("kit/new", b"n"), ("kit/tracked", b"t"), ("local-ignored", b"l")] {
        write(path, bytes);
    }
    for path in ["kit", "local-ignored"] {
        ignore(&g, g.repo(), path);
    }
    assert_eq!(
        g.snapshot_tree_excluding(&base, &[]).unwrap(),
        tree(&g, &[("keep", b"k"), ("kit/tracked", b"t")]),
    );
}
