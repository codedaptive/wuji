use crate::GitRefs;

pub fn list_refs_none_is_empty<G, K>(make: impl Fn() -> (G, K))
where
    G: GitRefs,
{
    let (g, _keep) = make();
    assert!(g.list_refs("refs/heads/").unwrap().is_empty());
}
