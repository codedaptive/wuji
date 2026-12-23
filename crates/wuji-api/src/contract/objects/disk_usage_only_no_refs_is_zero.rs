use crate::GitObjects;

pub fn disk_usage_only_no_refs_is_zero<G, K>(make: impl Fn() -> (G, K))
where
    G: GitObjects,
{
    let (g, _keep) = make();
    assert_eq!(g.disk_usage_only(&[]), Ok(0));
}
