use super::{clear_incoming, incoming_target, received_answer, OriginPush, Received};
use crate::landing::{evidence_fetched_op, integration_op, PublishError};
use gitio::{Git, Oid};
use oplog::{apply, apply_protected, new_op_id, unix_now, Op, ProtectedRef, RefMove};
use std::path::Path;

pub(crate) fn receive_branch(
    push: &OriginPush<'_>,
    origin: &Git,
    common: &Path,
    lease: Option<&Oid>,
    refname: String,
) -> Result<Received, PublishError> {
    let prefix = format!("refs/wuji/incoming/{}/evidence/", push.new);
    for (oid, incoming) in origin.list_refs(&prefix).map_err(PublishError::Git)? {
        let Some(target) = incoming_target(push.new, &incoming) else { continue };
        if origin.read_ref(&target).map_err(PublishError::Git)?.is_none() {
            let op = evidence_fetched_op(target, oid, push.change_id, push.actor, new_op_id(), unix_now());
            apply(origin, common, &op).map_err(PublishError::Oplog)?;
        }
    }
    let op = received_op(push, lease, &refname);
    let protected = [ProtectedRef { refname: refname.clone(), by: push.verb.into() }];
    let answer = received_answer(apply_protected(origin, common, &op, &protected), refname)?;
    clear_incoming(origin, common, push.new, push.change_id, push.actor)?;
    Ok(answer)
}

fn received_op(push: &OriginPush<'_>, lease: Option<&Oid>, refname: &str) -> Op {
    let kind = format!("{}-received", push.verb);
    let op_id = new_op_id();
    let at = unix_now();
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
