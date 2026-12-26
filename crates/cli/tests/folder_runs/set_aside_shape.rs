use crate::{set_aside_support::Fixture, support::{OwnDir, RepoDir, Shape}};
use gitio::Git;
use std::path::Path;
use wuji_api::GitRepo;

pub(crate) struct SetAsideShape<const RECEIPTS: bool>;

impl<const RECEIPTS: bool> Shape for SetAsideShape<RECEIPTS> {
    type Built = Fixture;
    const MAIN: &'static str = "";
    fn fresh() -> Fixture { Fixture::with_cap(RECEIPTS, wuji_types::DEFAULT_SIZE_CAP) }
    fn root(built: &Fixture) -> &Path { &built.repo.path }
    fn open(copy: OwnDir) -> Fixture {
        let repo = RepoDir::copied(copy);
        let git = Git::new(&repo.path);
        Fixture {
            common: git.common_dir().unwrap(),
            request: repo.path.join("request-folder"),
            tries: repo.path.join("tries"),
            repo, git, tmp: OwnDir::new(),
        }
    }
}
