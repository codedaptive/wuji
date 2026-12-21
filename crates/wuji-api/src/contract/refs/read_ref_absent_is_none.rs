use crate::GitRefs;

pub fn read_ref_absent_is_none<G, K>(make: impl Fn() -> (G, K))
where
    G: GitRefs,
{
    let (g, _keep) = make();
    assert_eq!(g.read_ref("refs/heads/missing").unwrap(), None);
}
