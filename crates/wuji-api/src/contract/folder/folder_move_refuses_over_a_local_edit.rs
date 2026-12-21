use crate::contract::{checkout, tree};
use crate::{GitFolder, GitObjects, GitRefs, GitRepo};
use wuji_types::FolderMoveOutcome;

pub fn folder_move_refuses_over_a_local_edit<G, K, W>(make: impl Fn() -> (G, K, W))
where
    G: GitFolder + GitRepo + GitObjects + GitRefs,
    W: Fn(&str, &[u8]),
{
    let (g, _keep, write) = make();
    let old = checkout(&g);
    let new = tree(&g, &[("a", b"new")]);
    write("a", b"local");
    assert_eq!(g.folder_move_with_receipts(g.repo(), &old, &new, &|_| false).unwrap(),
        FolderMoveOutcome::Refused(vec!["a".into()]));
    assert_eq!(g.index_tree(g.repo()).unwrap(), g.tree_of(&old).unwrap());
    assert_eq!(g.snapshot_tree_excluding(&old, &[]).unwrap(), tree(&g, &[("a", b"local")]));
}
