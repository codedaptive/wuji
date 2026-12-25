use gitio::Git;
use wuji_api::GitRepo;
use wuji_system::System;
use wuji_types::GitError;

use crate::with_op_log;

pub(crate) fn with_guarded_origin<R>(
    git: &Git,
    remote: &str,
    push: bool,
    act: impl FnOnce(Option<(&Git, &oplog::Log<'_, Git>)>) -> R,
) -> Result<R, GitError> {
    if !push {
        return Ok(act(None));
    }
    let Some(path) = land::local_origin(git, remote)? else { return Ok(act(None)) };
    let origin_git = Git::new(path);
    if !land::origin_guarded(&origin_git, &System) {
        return Ok(act(None));
    }
    let origin_common = origin_git.common_dir()?;
    Ok(with_op_log(&origin_git, &origin_common, |origin_log| act(Some((&origin_git, origin_log)))))
}
