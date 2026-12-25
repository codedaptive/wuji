use super::restore_support::{ACTOR, ZONE};
use crate::support::with_op_log;
use gitio::Git;
use wuji_api::LogOps;
use wuji_api::GitRepo;
use wuji_types::{HeldLockError, JoinRunError, LockName};

pub(super) fn caller<T>(
    git: &Git,
    folder: &std::path::Path,
    work: impl FnOnce(&oplog::Log<'_, Git>) -> Result<T, JoinRunError>,
) -> Result<T, JoinRunError> {
    let common = git.common_dir().unwrap();
    assert_eq!(git.git_dir(folder).unwrap(), common);
    match with_op_log(git, &common, |log| {
        log.with_lock(&LockName::Join(ZONE.into()), ACTOR, || {
            log.recover().map_err(|stop| JoinRunError::Oplog(stop.error))?;
            work(log)
        })
    }) {
        Ok(value) => Ok(value),
        Err(HeldLockError::Work(error)) => Err(error),
        Err(other) => panic!("caller lock: {other:?}"),
    }
}
