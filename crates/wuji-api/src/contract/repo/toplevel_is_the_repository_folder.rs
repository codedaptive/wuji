use crate::GitRepo;

pub fn toplevel_is_the_repository_folder<G, K>(make: impl Fn() -> (G, K))
where
    G: GitRepo,
{
    let (g, _keep) = make();
    let top = g.toplevel().unwrap();
    assert!(top.is_absolute());
    assert_eq!(top, g.repo());
}
