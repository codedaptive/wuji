use crate::landing::{
    decide_refused_push, judge_remote, publish_push_op, push_intent_close, push_landed, push_refusal, remote_origin,
    PublishError, PushResult, PushStepError,
};
use crate::squash::LandRefs;
use crate::origin::HotfixRefusal;
use gitio::{Git, Oid, PushLease, PushRef};
use oplog::{close_intent, new_op_id, op_label, open_remote_intent, unix_now, ChangeId, RefMove, RemoteIntentOutcome};
use std::path::Path;

#[allow(clippy::too_many_arguments)]
pub(crate) fn push_moving(
    git: &Git,
    common: &Path,
    refs: &LandRefs,
    expected: &Oid,
    lease: Option<&Oid>,
    new: &Oid,
    change_id: &ChangeId,
    evidence: Vec<(String, Oid)>,
    actor: &str,
) -> Result<PushResult, PushStepError> {
    let refname = format!("refs/heads/{}", refs.origin_branch);
    let mut op = publish_push_op(refs, lease, new, change_id, new_op_id(), actor, unix_now());
    let creations = evidence.iter().map(|(refname, oid)| RefMove { refname: refname.clone(), old: None, new: oid.clone() });
    op.moves.extend(creations);
    match open_remote_intent(git, common, &op, &refs.remote).map_err(PublishError::Oplog)? {
        RemoteIntentOutcome::Opened(_) => {}
        RemoteIntentOutcome::AlreadyOpen(found) | RemoteIntentOutcome::Repeated(found) => {
            return Err(PublishError::PushIntent { op_id: found.record.op_id, phase: found.record.phase }.into())
        }
    }
    let branch_lease = lease.map_or(PushLease::Absent, |at| PushLease::At(at.clone()));
    let branch = PushRef { refname: refname.clone(), new: Some(new.clone()), lease: branch_lease };
    let pushes: Vec<PushRef> = std::iter::once(branch)
        .chain(evidence.into_iter().map(|(refname, oid)| PushRef { refname, new: Some(oid), lease: PushLease::Absent }))
        .collect();
    let (remote, landed, decided) = match git.push_labelled(&refs.remote, &pushes, Some(&op_label(&op.op_id)), true) {
        Ok(outcomes) => match push_refusal(&pushes, outcomes) {
            None => (Some(new.clone()), true, Ok(PushResult::Pushed)),
            Some((refname, refusal)) => {
                let error = PublishError::PushRefused { refname, refusal: HotfixRefusal::Push(refusal) };
                refused(git, refs, expected, lease, new, error)?
            }
        },
        Err(error) => refused(git, refs, expected, lease, new, PublishError::Git(error))?,
    };
    if close_intent(common, &op.op_id, push_intent_close(remote.as_ref(), landed, &refname)).is_err() {
        return Err(PushStepError::NotRecorded { op_id: op.op_id, pushed: landed });
    }
    match decided? {
        PushResult::Moved => Ok(judge_remote(git, refs, expected)?.map_or(PushResult::Moved, PushResult::Stood)),
        decided => Ok(decided),
    }
}

type Refused = (Option<Oid>, bool, Result<PushResult, PublishError>);

/// The push did not go through as asked: the remote as read again, whether the push landed (push_landed), and what
/// decide_refused_push makes of it against `lease`, given new for a remote at or past new.
fn refused(
    git: &Git,
    refs: &LandRefs,
    expected: &Oid,
    lease: Option<&Oid>,
    new: &Oid,
    failure: PublishError,
) -> Result<Refused, PublishError> {
    let remote = remote_origin(git, refs)?;
    let landed = push_landed(git, refs, remote.as_ref(), expected, new)?;
    let seen = if landed { Some(new) } else { remote.as_ref() };
    let decided = decide_refused_push(seen, lease, new, failure);
    Ok((remote, landed, decided))
}
