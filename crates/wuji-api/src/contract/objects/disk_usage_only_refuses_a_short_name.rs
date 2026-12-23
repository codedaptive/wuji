use crate::GitObjects;

pub fn disk_usage_only_refuses_a_short_name<G, K>(make: impl Fn() -> (G, K))
where
    G: GitObjects,
{
    let (g, _keep) = make();
    assert_eq!(g.disk_usage_only(&["heads/main".into()]).unwrap_err().code, None);
}
