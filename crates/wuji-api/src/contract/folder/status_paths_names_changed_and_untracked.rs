use crate::contract::checkout;
use crate::{GitFolder, GitObjects, GitRefs, GitRepo};
use wuji_types::StatusPaths;

pub fn status_paths_names_changed_and_untracked<G, K, W>(make: impl Fn() -> (G, K, W))
where
    G: GitFolder + GitRepo + GitObjects + GitRefs,
    W: Fn(&str, &[u8]),
{
    let (g, _keep, write) = make();
    checkout(&g);
    write("a", b"edit");
    write("new", b"new");
    assert_eq!(g.status_paths(g.repo()).unwrap(), StatusPaths {
        changed: vec!["a".into()], untracked: vec!["new".into()], conflicted: vec![],
    });
}
