use super::{clear_incoming, receive_hotfix, HotfixRun, Received};
use crate::landing::PublishError;
use gitio::{Git, Oid};
use oplog::{recover, with_lock, HeldLockError, KillPidProbe, LockName, OplogError};
use std::path::Path;

pub(crate) fn receive_in_origin(
    run: &HotfixRun<'_>,
    origin_path: &Path,
    lease: Option<&Oid>,
) -> Result<Received, PublishError> {
    let origin = Git::new(origin_path);
    let common = origin.common_dir().map_err(PublishError::Git)?;
    let key = format!("publish-hotfix-received:{}", run.hotfix);
    with_lock(&origin, &common, &LockName::Land, &key, &KillPidProbe, || {
        recover(&origin, &common).map_err(PublishError::Oplog)?;
        let refname = format!("refs/heads/{}", run.refs.origin_branch);
        let found = origin.read_ref(&refname).map_err(PublishError::Git)?;
        let answer = if found.as_ref() == Some(run.hotfix) {
            Received::Landed
        } else if found.as_ref() != lease {
            Received::Moved { found }
        } else {
            return receive_hotfix(run, &origin, &common, lease, refname);
        };
        clear_incoming(&origin, &common, run.hotfix, run.change_id, run.actor)?;
        Ok(answer)
    })
    .map_err(|error| match error {
        HeldLockError::Lock(e) => PublishError::Oplog(OplogError::Lock(e)),
        HeldLockError::Oplog(e) => PublishError::Oplog(e),
        HeldLockError::Work(e) => e,
    })
}
