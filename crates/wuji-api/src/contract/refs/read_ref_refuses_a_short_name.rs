use crate::GitRefs;

pub fn read_ref_refuses_a_short_name<G, K>(make: impl Fn() -> (G, K))
where
    G: GitRefs,
{
    let (g, _keep) = make();
    assert_eq!(g.read_ref("main").unwrap_err().code, None);
}
