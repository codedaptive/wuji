use crate::contract::{commit, create_ref};
use crate::{GitFolder, GitObjects, GitRefs};

pub fn maintenance_succeeds<G, K, W>(make: impl Fn() -> (G, K, W))
where
    G: GitFolder + GitObjects + GitRefs,
    W: Fn(&str, &[u8]),
{
    let (g, _keep, _write) = make();
    let id = commit(&g, &[], &[], "root");
    create_ref(&g, "refs/heads/topic", &id);
    assert!(g.maintenance().is_ok());
    assert_eq!(g.read_ref("refs/heads/topic").unwrap(), Some(id));
}
