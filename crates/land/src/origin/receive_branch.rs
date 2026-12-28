use super::{clear_incoming, received_answer, OriginPush, Received};
use crate::landing::integration_op;
use wuji_api::{GitRefs, LogOps};
use wuji_types::{Oid, Op, ProtectedRef, PublishError, RefMove};

pub(crate) fn receive_branch<G: ?Sized + GitRefs, L: ?Sized + LogOps>(
    origin_git: &G,
    origin_log: &L,
    push: &OriginPush<'_>,
    lease: Option<&Oid>,
    refname: String,
) -> Result<Received, PublishError> {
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
