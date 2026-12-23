use crate::GitObjects;

pub fn disk_usage_only_refuses_a_bad_character<G, K>(make: impl Fn() -> (G, K))
where
    G: GitObjects,
{
    let (g, _keep) = make();
    for name in ["refs/heads/a..b", "refs/heads/a b"] {
        assert_eq!(g.disk_usage_only(&[name.into()]).unwrap_err().code, None, "{name}");
    }
}
