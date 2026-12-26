use super::{main_config, write_fixture_config, Config};
use gitio::Git;
use wuji_api::GitRepo;

pub(super) fn configure_main(git: &Git) -> Config {
    let config = main_config();
    write_fixture_config(git.repo(), &config).unwrap();
    config
}
