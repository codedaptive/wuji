use crate::contract::checkout;
use crate::{GitFolder, GitObjects, GitRefs, GitRepo};

pub fn worktree_add_list_remove<G, K, W>(make: impl Fn() -> (G, K, W))
where
    G: GitFolder + GitRepo + GitObjects + GitRefs,
    W: Fn(&str, &[u8]),
{
    let (g, _keep, _write) = make();
    let id = checkout(&g);
    let path = g.repo().join("linked");
    g.worktree_add(&path, &id, Some("topic")).unwrap();
    let copies = g.worktree_list().unwrap();
    assert_eq!(copies.len(), 2);
    let linked = copies.iter().find(|copy| copy.path == path).unwrap();
    assert_eq!(linked.head, Some(id));
    assert_eq!(linked.branch.as_deref(), Some("refs/heads/topic"));
    g.worktree_remove(&path, true).unwrap();
    let remaining = g.worktree_list().unwrap();
    assert_eq!(remaining.len(), 1);
    assert_eq!(remaining[0].path, g.repo());
}
