use crate::contract::checkout;
use crate::{GitFolder, GitObjects, GitRefs, GitRepo};
use wuji_types::StatusPaths;

pub fn worktree_add_leaves_the_folder_empty<G, K, W>(make: impl Fn() -> (G, K, W))
where
    G: GitFolder + GitRepo + GitObjects + GitRefs,
    W: Fn(&str, &[u8]),
{
    let (g, _keep, _write) = make();
    let id = checkout(&g);
    let path = g.repo().join("linked");
    g.worktree_add(&path, &id, Some("topic")).unwrap();
    assert_eq!(g.head(&path).unwrap(), (Some("refs/heads/topic".into()), Some(id)));
    assert!(g.worktree_list().unwrap().iter().any(|copy| copy.path == path));
    assert_eq!(g.index_tree(&path).unwrap(), g.tree_of_files(&[]).unwrap());
    assert_eq!(g.status_paths(&path).unwrap(), StatusPaths {
        changed: vec!["a".into()], untracked: vec![], conflicted: vec![],
    });
    assert_eq!(g.worktree_remove(&path, false).unwrap_err().code, Some(128));
}
