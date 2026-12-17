use crate::GitRepo;

pub fn hooks_path_setting_unset_is_none<G, K>(make: impl Fn() -> (G, K))
where
    G: GitRepo,
{
    let (g, _keep) = make();
    assert_eq!(g.hooks_path_setting().unwrap(), None);
}
