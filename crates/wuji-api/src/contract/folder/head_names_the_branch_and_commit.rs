use crate::contract::checkout;
use crate::{GitFolder, GitObjects, GitRefs, GitRepo};

pub fn head_names_the_branch_and_commit<G, K, W>(make: impl Fn() -> (G, K, W))
where
    G: GitFolder + GitRepo + GitObjects + GitRefs,
    W: Fn(&str, &[u8]),
{
    let (g, _keep, _write) = make();
    let id = checkout(&g);
    assert_eq!(g.head(g.repo()).unwrap(), (Some("refs/heads/main".into()), Some(id)));
}
