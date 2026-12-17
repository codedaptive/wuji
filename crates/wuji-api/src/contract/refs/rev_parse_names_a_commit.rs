use crate::contract::{commit, create_ref};
use crate::{GitObjects, GitRefs};

pub fn rev_parse_names_a_commit<G, K>(make: impl Fn() -> (G, K))
where
    G: GitRefs + GitObjects,
{
    let (g, _keep) = make();
    let id = commit(&g, &[], &[], "root");
    create_ref(&g, "refs/heads/topic", &id);
    assert_eq!(g.rev_parse("refs/heads/topic").unwrap(), Some(id));
}
