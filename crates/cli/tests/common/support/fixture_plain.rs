use super::{configure_main, fixture_template, main_repo, Fixture, OwnDir, PlainShape};
use wuji_api::GitRepo;

impl Fixture {
    pub fn plain() -> Self {
        fixture_template::<PlainShape>()
    }
    pub(super) fn plain_fresh() -> Self {
        let (owned, git, base) = main_repo(); let common = git.common_dir().unwrap();
        let init_args = configure_main(&git); let main = git.repo().to_path_buf();
        Self { root: owned.0.clone(), git, common, request: main.clone(), zone: main, base, init_args, _owned: owned, tmp: OwnDir::new() }
    }
}
