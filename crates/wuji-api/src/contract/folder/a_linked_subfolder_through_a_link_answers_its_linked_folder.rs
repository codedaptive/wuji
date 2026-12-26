use crate::contract::checkout;
use crate::{GitFolder, GitObjects, GitRefs, GitRepo};
use std::path::Path;

pub fn a_linked_subfolder_through_a_link_answers_its_linked_folder<G, K, W>(
    make: impl Fn() -> (G, K, W),
    link: impl Fn(&K, &Path, &Path),
) where
    G: GitFolder + GitRepo + GitObjects + GitRefs,
    W: Fn(&str, &[u8]),
{
    let (g, keep, write) = make();
    let id = checkout(&g);
    let linked = g.repo().join("linked");
    g.worktree_add(&linked, &id, Some("topic")).unwrap();
    write("linked/sub/file", b"keep");
    let door = g.repo().join("door");
    link(&keep, g.repo(), &door);
    let sub = door.join("linked").join("sub");

    assert_eq!(g.at(&sub).toplevel().unwrap(), linked);
    assert_eq!(g.head(&sub).unwrap(), (Some("refs/heads/topic".into()), Some(id)));
    let copies = g.worktree_list().unwrap();
    let entry = copies.iter().find(|copy| copy.path == linked).unwrap();
    assert_eq!(entry.admin_dir, Some(g.git_dir(&sub).unwrap()));
}
