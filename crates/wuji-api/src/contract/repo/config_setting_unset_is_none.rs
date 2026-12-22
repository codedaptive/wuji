use crate::GitRepo;

pub fn config_setting_unset_is_none<G, K>(make: impl Fn() -> (G, K))
where
    G: GitRepo,
{
    let (g, _keep) = make();
    assert_eq!(g.config_setting("wuji.contract.unset").unwrap(), None);
}
