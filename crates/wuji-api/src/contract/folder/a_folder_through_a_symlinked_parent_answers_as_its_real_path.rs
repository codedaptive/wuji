use crate::contract::checkout;
use crate::{GitFolder, GitObjects, GitRefs, GitRepo};
use std::path::Path;

pub fn a_folder_through_a_symlinked_parent_answers_as_its_real_path<G, K, W>(
    make: impl Fn() -> (G, K, W),
    link: impl Fn(&K, &Path, &Path),
) where
    G: GitFolder + GitRepo + GitObjects + GitRefs,
    W: Fn(&str, &[u8]),
{
    let (g, keep, _write) = make();
    let id = checkout(&g);
    let path = g.repo().join("linked");
    g.worktree_add(&path, &id, Some("topic")).unwrap();
    let door = g.repo().join("door");
    link(&keep, g.repo(), &door);
    assert_eq!(g.head(&door.join("linked")).unwrap(), (Some("refs/heads/topic".into()), Some(id)));
}
