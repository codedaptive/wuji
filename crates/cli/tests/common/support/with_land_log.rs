use gitio::Git;
use wuji_api::GitRepo;

pub fn with_land_log<R>(git: &Git, act: impl FnOnce(&oplog::Log<'_, Git>) -> R) -> R {
    let files = oplog::Files::at(&git.common_dir().unwrap());
    act(&oplog::Log::new(git, files.store()))
}
