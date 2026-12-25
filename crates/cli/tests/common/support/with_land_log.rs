use gitio::Git;
use wuji_api::GitRepo;

use super::with_op_log;

pub fn with_land_log<R>(git: &Git, act: impl FnOnce(&oplog::Log<'_, Git>) -> R) -> R {
    with_op_log(git, &git.common_dir().unwrap(), act)
}
