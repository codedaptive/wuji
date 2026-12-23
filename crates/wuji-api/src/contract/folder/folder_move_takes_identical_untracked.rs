use crate::contract::{checkout, tree};
use crate::{GitFolder, GitObjects, GitRefs, GitRepo};
use wuji_types::FolderMoveOutcome;

pub fn folder_move_takes_identical_untracked<G, K, W>(make: impl Fn() -> (G, K, W))
where
    G: GitFolder + GitRepo + GitObjects + GitRefs,
    W: Fn(&str, &[u8]),
{
    for (bytes, expected) in [
        (b"x\n".as_slice(), FolderMoveOutcome::Moved),
        (b"other", FolderMoveOutcome::Refused(vec!["x".into()])),
    ] {
        let (g, _keep, write) = make();
        let old = checkout(&g);
        let new = tree(&g, &[("a", b"base\n"), ("x", b"x\n")]);
        write("x", bytes);
        assert_eq!(g.folder_move_with_receipts(g.repo(), &old, &new, &|_| false).unwrap(), expected);
        let index = match expected {
            FolderMoveOutcome::Moved => new,
            FolderMoveOutcome::Refused(_) => g.tree_of(&old).unwrap(),
        };
        assert_eq!(g.index_tree(g.repo()).unwrap(), index);
    }
}
