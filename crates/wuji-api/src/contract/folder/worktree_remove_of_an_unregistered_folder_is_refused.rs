use crate::contract::checkout;
use crate::{GitFolder, GitObjects, GitRefs, GitRepo};

pub fn worktree_remove_of_an_unregistered_folder_is_refused<G, K, W>(
    make: impl Fn() -> (G, K, W),
) where
    G: GitFolder + GitRepo + GitObjects + GitRefs,
    W: Fn(&str, &[u8]),
{
    let (g, _keep, write) = make();
    checkout(&g);
    write("stray/keep", b"keep");
    let path = g.repo().join("stray");
    let error = g.worktree_remove(&path, true).unwrap_err();
    assert_eq!(error.code, Some(128));
    assert_eq!(error.stderr, format!("fatal: '{}' is not a working tree", path.display()));
}
