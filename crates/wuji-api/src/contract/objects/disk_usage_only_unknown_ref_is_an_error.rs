use crate::GitObjects;

pub fn disk_usage_only_unknown_ref_is_an_error<G, K>(make: impl Fn() -> (G, K))
where
    G: GitObjects,
{
    let (g, _keep) = make();
    assert!(g.disk_usage_only(&["refs/heads/missing".into()]).is_err());
}
