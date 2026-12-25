use super::restore_support::{ACTOR, ZONE};
use gitio::Git;
use oplog::{with_lock, KillPidProbe};
use wuji_api::GitRepo;
use wuji_types::{HeldLockError, JoinRunError, LockName};

pub(super) fn caller<T>(
    git: &Git,
    folder: &std::path::Path,
    work: impl FnOnce(&oplog::Log<'_, Git>) -> Result<T, JoinRunError>,
) -> Result<T, JoinRunError> {
    let common = git.common_dir().unwrap();
    assert_eq!(git.git_dir(folder).unwrap(), common);
    let files = oplog::Files::at(&common);
    let log = oplog::Log::new(git, files.store());
    match with_lock(
        git,
        &common,
        &LockName::Join(ZONE.into()),
        ACTOR,
        &KillPidProbe,
        || {
            oplog::recover(git, &common).map_err(JoinRunError::Oplog)?;
            work(&log)
        },
    ) {
        Ok(value) => Ok(value),
        Err(HeldLockError::Work(error)) => Err(error),
        Err(other) => panic!("caller lock: {other:?}"),
    }
}
