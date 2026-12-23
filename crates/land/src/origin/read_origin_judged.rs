use super::guarded_origin;
use crate::landing::{judge_remote, push_landed, remote_origin, settle_push_intent, PublishError, RemoteStand};
use crate::squash::LandRefs;
use gitio::{Git, Oid};
use oplog::{recover, with_lock, HeldLockError, KillPidProbe, LockName, OplogError};
use std::path::Path;

pub(crate) fn read_origin_judged(
    git: &Git,
    common: &Path,
    refs: &LandRefs,
    expected: &Oid,
    new: &Oid,
    verb: &str,
) -> Result<(Option<Oid>, bool, Option<RemoteStand>), PublishError> {
    let read = || {
        let remote = remote_origin(git, refs)?;
        let landed = push_landed(git, refs, remote.as_ref(), expected, new)?;
        settle_push_intent(common, refs, new, remote.as_ref(), landed)?;
        let stand = if !landed && remote.as_ref() != Some(expected) {
            judge_remote(git, refs, expected)?
        } else {
            None
        };
        Ok((remote, landed, stand))
    };
    let Some(path) = guarded_origin(git, &refs.remote)? else { return read() };
    let origin = Git::new(&path);
    let origin_common = origin.common_dir().map_err(PublishError::Git)?;
    let key = format!("{verb}-read:{new}");
    with_lock(&origin, &origin_common, &LockName::Land, &key, &KillPidProbe, || {
        recover(&origin, &origin_common).map_err(PublishError::Oplog)?;
        read()
    })
    .map_err(|error| match error {
        HeldLockError::Lock(e) => PublishError::Oplog(OplogError::Lock(e)),
        HeldLockError::Oplog(e) => PublishError::Oplog(e),
        HeldLockError::Work(e) => e,
    })
}
