use crate::{GitFolder, GitObjects, GitRepo};

pub fn bare_linked_toplevel_is_its_own_folder<G, K>(make: impl Fn() -> (G, K))
where
    G: GitFolder + GitRepo + GitObjects,
{
    let (g, _keep) = make();
    let commit = crate::contract::commit(&g, &[("a", b"a")], &[], "base");
    let linked = g.repo().with_file_name("linked");
    g.worktree_add(&linked, &commit, None).unwrap();
    assert_eq!(g.at(&linked).toplevel(), Ok(linked));
    assert_eq!(g.toplevel().unwrap_err().code, Some(128));
}
