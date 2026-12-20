use crate::GitRefs;

pub fn rev_parse_unknown_is_none<G, K>(make: impl Fn() -> (G, K))
where
    G: GitRefs,
{
    let (g, _keep) = make();
    assert_eq!(g.rev_parse("refs/heads/unknown").unwrap(), None);
}
