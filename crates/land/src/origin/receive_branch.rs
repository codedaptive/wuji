use super::{clear_incoming, incoming_target, received_answer, OriginPush, Received};
use crate::landing::{evidence_fetched_op, integration_op};
use wuji_api::{GitRefs, LogOps};
use wuji_types::{Oid, Op, ProtectedRef, PublishError, RefMove};

pub(crate) fn receive_branch<G: ?Sized + GitRefs, L: ?Sized + LogOps>(
    origin_git: &G,
    origin_log: &L,
    push: &OriginPush<'_>,
    lease: Option<&Oid>,
    refname: String,
) -> Result<Received, PublishError> {
    let prefix = format!("refs/wuji/incoming/{}/evidence/", push.new);
    for (oid, incoming) in origin_git.list_refs(&prefix).map_err(PublishError::Git)? {
        let Some(target) = incoming_target(push.new, &incoming) else { continue };
        if origin_git.read_ref(&target).map_err(PublishError::Git)?.is_none() {
            let op_id = origin_log.new_op_id();
            let op = evidence_fetched_op(target, oid, push.change_id, push.actor, op_id, origin_log.unix_now());
            origin_log.apply(&op).map_err(PublishError::Oplog)?;
        }
    }
    let op = received_op(push, lease, &refname, origin_log.new_op_id(), origin_log.unix_now());
    let protected = [ProtectedRef { refname: refname.clone(), by: push.verb.into() }];
    let answer = received_answer(origin_log.apply_protected(&op, &protected), refname)?;
    clear_incoming(origin_git, origin_log, push.new, push.change_id, push.actor)?;
    Ok(answer)
}

fn received_op(push: &OriginPush<'_>, lease: Option<&Oid>, refname: &str, op_id: String, at: u64) -> Op {
    let kind = format!("{}-received", push.verb);
    if let Some(old) = lease {
        return integration_op(&kind, refname, old, push.new, push.change_id, op_id, push.actor, at);
    }
    Op {
        key: format!("{kind}:{refname}:absent:{}:{op_id}", push.new),
        op_id,
        actor: push.actor.into(),
        reason: format!("{kind} {} creates {refname} at {}", push.change_id, push.new),
        kind,
        at,
        moves: vec![RefMove { refname: refname.into(), old: None, new: push.new.clone() }],
    }
}
