use crate::contract::{checkout, tree};
use crate::{GitFolder, GitObjects, GitRefs, GitRepo};
use wuji_types::FolderMoveOutcome;

pub fn folder_move_moves_index_and_files<G, K, W>(make: impl Fn() -> (G, K, W))
where
    G: GitFolder + GitRepo + GitObjects + GitRefs,
    W: Fn(&str, &[u8]),
{
    let (g, _keep, _write) = make();
    let old = checkout(&g);
    let new = tree(&g, &[("a", b"new")]);
    assert_eq!(g.folder_move_with_receipts(g.repo(), &old, &new, &|_| false).unwrap(),
        FolderMoveOutcome::Moved);
    assert_eq!(g.index_tree(g.repo()).unwrap(), new);
    assert_eq!(g.snapshot_tree_excluding(&old, &[]).unwrap(), new);
    assert_eq!(g.head(g.repo()).unwrap().1, Some(old));
}
