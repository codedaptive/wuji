use super::{incoming_pushes, origin_rule_refusal, receive_in_origin, OriginPush, Received};
use crate::landing::{
    judge_remote, publish_push_op, push_intent_close, push_moving, push_refusal, remote_origin, PushResult,
    PushStepError,
};
use std::path::Path;
use wuji_api::{FileSystem, GitFolder, GitHistory, GitObjects, GitRefs, GitRemote, GitRepo, LogOps};
use wuji_types::{
    op_label, HeldLockError, HotfixRefusal, LockName, Oid, Op, OplogError, PublishError, RemoteIntentOutcome,
};

pub(crate) fn push_guarded_origin<
    G: ?Sized + GitRefs + GitObjects + GitHistory + GitRemote,
    L: ?Sized + LogOps,
    G2: ?Sized + GitRepo + GitRefs + GitObjects + GitFolder,
    L2: LogOps,
>(
    git: &G,
    log: &L,
    origin: Option<(&G2, &L2)>,
    fs: &dyn FileSystem,
    push: &OriginPush<'_>,
    lease: Option<&Oid>,
    evidence: Vec<(String, Oid)>,
) -> Result<PushResult, PushStepError> {
    let Some((origin_git, origin_log)) = origin else {
        return push_moving(git, log, push.refs, push.expected, lease, push.new, push.change_id, evidence, push.actor);
    };
    let origin_common = origin_git.common_dir().map_err(PublishError::Git)?;
    let refname = format!("refs/heads/{}", push.refs.origin_branch);
    let key = format!("{}-received:{}", push.verb, push.new);
    let (op, received) = origin_log
        .with_lock(&LockName::Land, &key, || {
            push_locked(git, log, origin_git, origin_log, fs, push, &origin_common, lease, &evidence, &refname)
        })
        .map_err(|error| match error {
            HeldLockError::Lock(e) => PublishError::Oplog(OplogError::Lock(e)).into(),
            HeldLockError::Oplog(e) => PublishError::Oplog(e).into(),
            HeldLockError::Work(e) => e,
        })?;
    let remote = remote_origin(git, push.refs)?;
    let landed = received.is_ok() && remote.as_ref() == Some(push.new);
    if log.close_intent(&op.op_id, push_intent_close(remote.as_ref(), landed, &refname)).is_err() {
        return Err(PushStepError::NotRecorded { op_id: op.op_id, pushed: landed });
    }
    match received? {
        Received::Landed => Ok(PushResult::Pushed),
        Received::Moved { .. } => {
            Ok(judge_remote(git, push.refs, push.expected)?.map_or(PushResult::Moved, PushResult::Stood))
        }
        Received::Refused { refname, refusal } => {
            Err(PublishError::PushRefused { refname, refusal: HotfixRefusal::Guard(refusal) }.into())
        }
    }
}

#[allow(clippy::too_many_arguments)]
fn push_locked<
    G: ?Sized + GitRefs + GitObjects + GitRemote,
    L: ?Sized + LogOps,
    G2: ?Sized + GitRefs + GitObjects + GitFolder,
    L2: ?Sized + LogOps,
>(
    git: &G,
    log: &L,
    origin_git: &G2,
    origin_log: &L2,
    fs: &dyn FileSystem,
    push: &OriginPush<'_>,
    origin_common: &Path,
    lease: Option<&Oid>,
    evidence: &[(String, Oid)],
    refname: &str,
) -> Result<(Op, Result<Received, PublishError>), PushStepError> {
    origin_log.recover().map_err(|stopped| PublishError::Oplog(stopped.error))?;
    if let Some(text) = origin_rule_refusal(git, origin_git, fs, push, origin_common)? {
        return Err(PublishError::PushRefused {
            refname: refname.to_owned(),
            refusal: HotfixRefusal::Guard(text),
        }
        .into());
    }
    let paths = crate::attached_checkouts(origin_git, &push.refs.origin_branch).map_err(PublishError::Git)?;
    if !paths.is_empty() {
        return Err(PublishError::CheckedOut { branch: push.refs.origin_branch.clone(), paths }.into());
    }
    let op = publish_push_op(push.refs, lease, push.new, push.change_id, log.new_op_id(), push.actor, log.unix_now());
    match log.open_remote_intent(&op, &push.refs.remote).map_err(PublishError::Oplog)? {
        RemoteIntentOutcome::Opened(_) => {}
        RemoteIntentOutcome::AlreadyOpen(found) | RemoteIntentOutcome::Repeated(found) => {
            return Err(PublishError::PushIntent { op_id: found.record.op_id, phase: found.record.phase }.into());
        }
    }
    let pushes = incoming_pushes(push.new, evidence, push.layout);
    let received = match git.push_labelled(&push.refs.remote, &pushes, Some(&op_label(&op.op_id)), true) {
        Ok(outcomes) => match push_refusal(&pushes, outcomes) {
            Some((refname, refusal)) => Err(PublishError::PushRefused {
                refname,
                refusal: HotfixRefusal::Push(refusal),
            }),
            None => receive_in_origin(origin_git, origin_log, push, lease),
        },
        Err(error) => Err(PublishError::Git(error)),
    };
    Ok((op, received))
}
