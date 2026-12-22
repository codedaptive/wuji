use crate::contract::{commit, create_ref};
use crate::{GitObjects, GitRefs};

pub fn read_ref_gives_the_value<G, K>(make: impl Fn() -> (G, K))
where
    G: GitRefs + GitObjects,
{
    let (g, _keep) = make();
    let id = commit(&g, &[], &[], "root");
    create_ref(&g, "refs/heads/topic", &id);
    assert_eq!(g.read_ref("refs/heads/topic").unwrap(), Some(id));
}
