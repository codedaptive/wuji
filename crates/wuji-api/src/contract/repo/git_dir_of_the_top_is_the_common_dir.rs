use crate::GitRepo;

pub fn git_dir_of_the_top_is_the_common_dir<G, K>(make: impl Fn() -> (G, K))
where
    G: GitRepo,
{
    let (g, _keep) = make();
    let dir = g.git_dir(g.repo()).unwrap();
    assert!(dir.is_absolute());
    assert_eq!(dir, g.common_dir().unwrap());
}
