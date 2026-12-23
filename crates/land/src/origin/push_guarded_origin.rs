use super::{incoming_pushes, origin_rule_refusal, receive_in_origin, HotfixRefusal, OriginPush, Received};
use crate::landing::{
    judge_remote, publish_push_op, push_intent_close, push_refusal, remote_origin, PublishError, PushResult,
    PushStepError,
};
use gitio::{Git, Oid};
use oplog::{
    close_intent, new_op_id, op_label, open_remote_intent, recover, unix_now, with_lock, HeldLockError,
    KillPidProbe, LockName, Op, OplogError, RemoteIntentOutcome,
};
use std::path::Path;

pub(crate) fn push_guarded_origin(
    push: &OriginPush<'_>,
    origin_path: &Path,
    lease: Option<&Oid>,
    evidence: Vec<(String, Oid)>,
) -> Result<PushResult, PushStepError> {
    let origin = Git::new(origin_path);
    let common = origin.common_dir().map_err(PublishError::Git)?;
    let refname = format!("refs/heads/{}", push.refs.origin_branch);
    let key = format!("{}-received:{}", push.verb, push.new);
    let (op, received) = with_lock(&origin, &common, &LockName::Land, &key, &KillPidProbe, || {
        push_locked(push, &origin, &common, lease, &evidence, &refname)
    })
    .map_err(|error| match error {
        HeldLockError::Lock(e) => PublishError::Oplog(OplogError::Lock(e)).into(),
        HeldLockError::Oplog(e) => PublishError::Oplog(e).into(),
        HeldLockError::Work(e) => e,
    })?;
    let remote = remote_origin(push.git, push.refs)?;
    let landed = received.is_ok() && remote.as_ref() == Some(push.new);
    if close_intent(push.common, &op.op_id, push_intent_close(remote.as_ref(), landed, &refname)).is_err() {
        return Err(PushStepError::NotRecorded { op_id: op.op_id, pushed: landed });
    }
    match received? {
        Received::Landed => Ok(PushResult::Pushed),
        Received::Moved { .. } => {
            Ok(judge_remote(push.git, push.refs, push.expected)?.map_or(PushResult::Moved, PushResult::Stood))
        }
        Received::Refused { refname, refusal } => {
            Err(PublishError::PushRefused { refname, refusal: HotfixRefusal::Guard(refusal) }.into())
        }
    }
}

fn push_locked(
    push: &OriginPush<'_>,
    origin: &Git,
    common: &Path,
    lease: Option<&Oid>,
    evidence: &[(String, Oid)],
    refname: &str,
) -> Result<(Op, Result<Received, PublishError>), PushStepError> {
    recover(origin, common).map_err(PublishError::Oplog)?;
    if let Some(text) = origin_rule_refusal(push, origin, common)? {
        return Err(PublishError::PushRefused {
            refname: refname.to_owned(),
            refusal: HotfixRefusal::Guard(text),
        }
        .into());
    }
    let op = publish_push_op(push.refs, lease, push.new, push.change_id, new_op_id(), push.actor, unix_now());
    match open_remote_intent(push.git, push.common, &op, &push.refs.remote).map_err(PublishError::Oplog)? {
        RemoteIntentOutcome::Opened(_) => {}
        RemoteIntentOutcome::AlreadyOpen(found) | RemoteIntentOutcome::Repeated(found) => {
            return Err(PublishError::PushIntent { op_id: found.record.op_id, phase: found.record.phase }.into());
        }
    }
    let pushes = incoming_pushes(push.new, evidence, push.layout);
    let received = match push.git.push_labelled(&push.refs.remote, &pushes, Some(&op_label(&op.op_id)), true) {
        Ok(outcomes) => match push_refusal(&pushes, outcomes) {
            Some((refname, refusal)) => Err(PublishError::PushRefused {
                refname,
                refusal: HotfixRefusal::Push(refusal),
            }),
            None => receive_in_origin(push, origin, common, lease),
        },
        Err(error) => Err(PublishError::Git(error)),
    };
    Ok((op, received))
}
