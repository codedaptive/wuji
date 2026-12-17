use crate::contract::tree;
use crate::{GitFolder, GitObjects, GitRepo};
use std::path::Path;
use wuji_types::FolderMoveOutcome;

pub fn folder_move_overwrites_a_receipt<G, K, W>(make: impl Fn() -> (G, K, W))
where
    G: GitFolder + GitRepo + GitObjects,
    W: Fn(&str, &[u8]),
{
    let (g, _keep, write) = make();
    let old = tree(&g, &[]);
    let new = tree(&g, &[("a", b"new")]);
    write("a", b"receipt");
    assert_eq!(g.folder_move_with_receipts(g.repo(), &old, &new, &|p| p == Path::new("a")).unwrap(),
        FolderMoveOutcome::Moved);
    assert_eq!(g.index_tree(g.repo()).unwrap(), new);
    assert_eq!(g.snapshot_tree_excluding(&old, &[]).unwrap(), new);
}
