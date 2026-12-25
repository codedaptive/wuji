use super::{fetch_branch, holds, promote_op};
use crate::landing::{push_intent_close, push_refusal};
use wuji_api::{GitHistory, GitRefs, GitRemote, LogOps};
use wuji_types::{op_label, Oid, PromoteError, PushLease, PushRef, RemoteIntentOutcome};

pub(super) fn push_promote<G: ?Sized + GitRefs + GitRemote + GitHistory, L: ?Sized + LogOps>(
    git: &G,
    log: &L,
    remote: &str,
    branch: &str,
    found: Option<&Oid>,
    to: &Oid,
    actor: &str,
) -> Result<(), PromoteError> {
    let refname = format!("refs/heads/{branch}");
    let op = promote_op(Some(remote), &refname, found, to, log.new_op_id(), actor, log.unix_now());
    match log.open_remote_intent(&op, remote).map_err(PromoteError::Oplog)? {
        RemoteIntentOutcome::Opened(_) => {}
        RemoteIntentOutcome::AlreadyOpen(r) | RemoteIntentOutcome::Repeated(r) => {
            return Err(PromoteError::OpFailed(r.record));
        }
    }
    let pushes = [PushRef {
        refname: refname.clone(),
        new: Some(to.clone()),
        lease: found.cloned().map_or(PushLease::Absent, PushLease::At),
    }];
    let failure = match git.push_labelled(remote, &pushes, Some(&op_label(&op.op_id)), true) {
        Ok(results) => push_refusal(&pushes, results).map(|(refname, refusal)| PromoteError::PushRefused { refname, refusal }),
        Err(e) => Some(PromoteError::Git(e)),
    };
    let (now, result) = match failure {
        None => (Some(to.clone()), Ok(())),
        Some(error) => {
            let now = fetch_branch(git, remote, branch)?;
            let result = match now.as_ref() {
                tip if holds(git, tip, to)? => Ok(()),
                Some(tip) if Some(tip) != found => Err(PromoteError::RemoteDiverged { found: tip.clone(), to: to.clone() }),
                _ => Err(error),
            };
            (now, result)
        }
    };
    let pushed = result.is_ok();
    if log.close_intent(&op.op_id, push_intent_close(now.as_ref(), pushed, &refname)).is_err() {
        return Err(PromoteError::PushNotRecorded { op_id: op.op_id, pushed });
    }
    result
}
