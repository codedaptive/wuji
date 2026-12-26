use crate::GitRepo;

pub fn git_dir_of_a_missing_folder_is_no_folder<G, K>(make: impl Fn() -> (G, K))
where
    G: GitRepo,
{
    let (g, _keep) = make();
    let missing = g.repo().join("no-such-folder");
    assert_eq!(g.git_dir(&missing).unwrap_err().is_no_folder(), Some(missing.as_path()));
}
