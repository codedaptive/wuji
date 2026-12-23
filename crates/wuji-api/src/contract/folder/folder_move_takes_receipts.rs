use crate::contract::{checkout, tree};
use crate::{GitFolder, GitObjects, GitRefs, GitRepo};
use std::path::Path;
use wuji_types::FolderMoveOutcome;

pub fn folder_move_takes_receipts<G, K, W>(make: impl Fn() -> (G, K, W))
where
    G: GitFolder + GitRepo + GitObjects + GitRefs,
    W: Fn(&str, &[u8]),
{
    for (matched, expected) in [
        (true, FolderMoveOutcome::Moved),
        (false, FolderMoveOutcome::Refused(vec!["receipts/r".into()])),
    ] {
        let (g, _keep, write) = make();
        let old = checkout(&g);
        let new = tree(&g, &[("a", b"base\n"), ("receipts/r", b"new\n")]);
        write("receipts/r", b"stale");
        let receipt = |path: &Path| matched && path == Path::new("receipts/r");
        assert_eq!(g.folder_move_with_receipts(g.repo(), &old, &new, &receipt).unwrap(), expected);
        let index = if matched { new } else { g.tree_of(&old).unwrap() };
        assert_eq!(g.index_tree(g.repo()).unwrap(), index);
        if matched {
            assert_eq!(g.snapshot_tree_excluding(&old, &[]).unwrap(), index);
        }
        assert_eq!(g.head(g.repo()).unwrap(), (Some("refs/heads/main".into()), Some(old)));
    }
}
