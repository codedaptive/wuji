use crate::GitRefs;

pub fn check_ref_format_valid_is_true<G, K>(make: impl Fn() -> (G, K))
where
    G: GitRefs,
{
    let (g, _keep) = make();
    assert!(g.check_ref_format("refs/heads/topic").unwrap());
}
