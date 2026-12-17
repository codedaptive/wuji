use super::{incoming_pushes, receive_in_origin, HotfixRun, Received};
use crate::landing::{
    judge_remote, publish_push_op, push_intent_close, push_refusal, remote_origin, PublishError, PushResult,
    PushStepError,
};
use gitio::{Oid, PushRefusal};
use oplog::{close_intent, new_op_id, op_label, open_remote_intent, unix_now, RemoteIntentOutcome};
use std::path::Path;

pub(crate) fn push_guarded_origin(
    run: &HotfixRun<'_>,
    origin_path: &Path,
    lease: Option<&Oid>,
    evidence: Vec<(String, Oid)>,
) -> Result<PushResult, PushStepError> {
    let op = publish_push_op(run.refs, lease, run.hotfix, run.change_id, new_op_id(), run.actor, unix_now());
    match open_remote_intent(run.git, run.common, &op, &run.refs.remote).map_err(PublishError::Oplog)? {
        RemoteIntentOutcome::Opened(_) => {}
        RemoteIntentOutcome::AlreadyOpen(found) | RemoteIntentOutcome::Repeated(found) => {
            return Err(PublishError::PushIntent { op_id: found.record.op_id, phase: found.record.phase }.into());
        }
    }
    let pushes = incoming_pushes(run.hotfix, &evidence);
    let received = match run.git.push_labelled(&run.refs.remote, &pushes, Some(&op_label(&op.op_id)), true) {
        Ok(outcomes) => match push_refusal(&pushes, outcomes) {
            Some((refname, refusal)) => Err(PublishError::PushRefused { refname, refusal }),
            None => Ok(receive_in_origin(run, origin_path, lease)?),
        },
        Err(error) => Err(PublishError::Git(error)),
    };
    let remote = remote_origin(run.git, run.refs)?;
    let landed = received.is_ok() && remote.as_ref() == Some(run.hotfix);
    let refname = format!("refs/heads/{}", run.refs.origin_branch);
    if close_intent(run.common, &op.op_id, push_intent_close(remote.as_ref(), landed, &refname)).is_err() {
        return Err(PushStepError::NotRecorded { op_id: op.op_id, pushed: landed });
    }
    match received? {
        Received::Landed => Ok(PushResult::Pushed),
        Received::Moved { .. } => {
            Ok(judge_remote(run.git, run.refs, run.origin)?.map_or(PushResult::Moved, PushResult::Stood))
        }
        Received::Refused { refname, refusal } => {
            Err(PublishError::PushRefused { refname, refusal: PushRefusal::Other(refusal) }.into())
        }
    }
}
