use crate::contract::checkout;
use crate::{GitFolder, GitObjects, GitRefs, GitRepo};

pub fn git_dir_of_a_linked_worktree_is_its_admin_dir<G, K, W>(make: impl Fn() -> (G, K, W))
where
    G: GitFolder + GitRepo + GitObjects + GitRefs,
    W: Fn(&str, &[u8]),
{
    let (g, _keep, _write) = make();
    let id = checkout(&g);
    let path = g.repo().join("linked");
    g.worktree_add(&path, &id, Some("topic")).unwrap();
    let dir = g.git_dir(&path).unwrap();
    let common = g.common_dir().unwrap();
    assert!(dir.is_absolute());
    assert_ne!(dir, common);
    assert!(dir.starts_with(common.join("worktrees")));
    let copies = g.worktree_list().unwrap();
    let linked = copies.iter().find(|copy| copy.path == path).unwrap();
    assert_eq!(linked.admin_dir, Some(dir));
}
