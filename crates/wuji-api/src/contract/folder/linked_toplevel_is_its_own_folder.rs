use crate::contract::checkout;
use crate::{GitFolder, GitObjects, GitRefs, GitRepo};

pub fn linked_toplevel_is_its_own_folder<G, K, W>(make: impl Fn() -> (G, K, W))
where
    G: GitFolder + GitRepo + GitObjects + GitRefs,
    W: Fn(&str, &[u8]),
{
    let (g, _keep, _write) = make();
    let id = checkout(&g);
    let linked = g.repo().join("linked");
    g.worktree_add(&linked, &id, Some("topic")).unwrap();
    assert_eq!(g.at(&linked).toplevel().unwrap(), linked);
    assert_eq!(g.toplevel().unwrap(), g.repo());
}
