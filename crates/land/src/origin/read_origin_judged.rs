use crate::landing::{judge_remote, push_landed, remote_origin, settle_push_intent, RemoteStand};
use wuji_api::{GitHistory, GitRefs, GitRemote, LogOps};
use wuji_types::{HeldLockError, LandRefs, LockName, Oid, OplogError, PublishError};

pub(crate) fn read_origin_judged<
    G: ?Sized + GitRefs + GitHistory + GitRemote,
    L: ?Sized + LogOps,
    G2: ?Sized,
    L2: LogOps,
>(
    git: &G,
    log: &L,
    origin: Option<(&G2, &L2)>,
    refs: &LandRefs,
    expected: &Oid,
    new: &Oid,
    verb: &str,
) -> Result<(Option<Oid>, bool, Option<RemoteStand>), PublishError> {
    let read = || {
        let remote = remote_origin(git, refs)?;
        let landed = push_landed(git, refs, remote.as_ref(), expected, new)?;
        settle_push_intent(log, refs, new, remote.as_ref(), landed)?;
        let stand = if !landed && remote.as_ref() != Some(expected) {
            judge_remote(git, refs, expected)?
        } else {
            None
        };
        Ok((remote, landed, stand))
    };
    let Some((_, origin_log)) = origin else {
        return read();
    };
    let key = format!("{verb}-read:{new}");
    origin_log
        .with_lock(&LockName::Land, &key, || {
            origin_log.recover().map_err(|stopped| PublishError::Oplog(stopped.error))?;
            read()
        })
        .map_err(|error| match error {
            HeldLockError::Lock(e) => PublishError::Oplog(OplogError::Lock(e)),
            HeldLockError::Oplog(e) => PublishError::Oplog(e),
            HeldLockError::Work(e) => e,
        })
}
