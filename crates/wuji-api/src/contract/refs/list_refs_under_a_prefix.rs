use crate::contract::{commit, create_ref};
use crate::{GitObjects, GitRefs};

pub fn list_refs_under_a_prefix<G, K>(make: impl Fn() -> (G, K))
where
    G: GitRefs + GitObjects,
{
    let (g, _keep) = make();
    let id = commit(&g, &[], &[], "root");
    create_ref(&g, "refs/heads/topic", &id);
    create_ref(&g, "refs/tags/other", &id);
    assert_eq!(g.list_refs("refs/heads/").unwrap(), [(id, "refs/heads/topic".into())]);
}
