use super::{Fixture, REQUEST, TRY_PREFIX};
use crate::support::{OwnDir, RepoDir, Shape};
use gitio::Git;
use std::path::Path;
use wuji_api::{GitRefs, GitRepo};
use wuji_types::TRYSNAP_REF_PREFIX;

pub(super) struct KeepShape;

impl Shape for KeepShape {
    type Built = Fixture;
    const MAIN: &'static str = "";
    fn fresh() -> Fixture { Fixture::fresh() }
    fn root(built: &Fixture) -> &Path { &built.repo.path }
    fn open(copy: OwnDir) -> Fixture {
        let repo = RepoDir::copied(copy);
        let git = Git::new(&repo.path);
        let tip = |name: &str| git.read_ref(name).unwrap().unwrap();
        Fixture {
            common: git.common_dir().unwrap(),
            request: repo.path.join("request-folder"),
            dir: repo.path.join("tries"),
            request_tip: tip(REQUEST),
            tips: (1..=2).map(|k| tip(&format!("{TRY_PREFIX}{k}"))).collect(),
            trysnaps: (1..=2).map(|k| tip(&format!("{TRYSNAP_REF_PREFIX}core/task/{k}"))).collect(),
            repo, git, tmp: OwnDir::new(),
        }
    }
}
