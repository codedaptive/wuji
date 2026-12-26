use super::{fixture_partners::Partners, OwnDir, RepoDir, Shape, ZONE};
use gitio::Git;
use std::path::Path;
use wuji_api::GitRefs;

pub(super) struct PartnersShape;

impl Shape for PartnersShape {
    type Built = Partners;
    const MAIN: &'static str = "";
    fn fresh() -> Partners { Partners::fresh() }
    fn root(built: &Partners) -> &Path { &built.repo.path }
    fn open(copy: OwnDir) -> Partners {
        let repo = RepoDir::copied(copy);
        let git = Git::new(&repo.path);
        Partners {
            base: git.read_ref(ZONE).unwrap().unwrap(),
            web: git.read_ref("refs/heads/zone/web").unwrap().unwrap(),
            request: repo.path.join("request"),
            repo, git, tmp: OwnDir::new(),
        }
    }
}
