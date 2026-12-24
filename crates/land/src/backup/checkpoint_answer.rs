use super::Checkpoint;
use crate::landing::push_refusal;
use wuji_types::{Oid, PushOutcome, PushRef, PushRefusal};

pub(crate) fn checkpoint_answer(
    tip: &Oid,
    pushes: &[PushRef],
    outcomes: Vec<PushOutcome>,
    listed: &[(Oid, String)],
) -> Checkpoint {
    if outcomes.len() != pushes.len() {
        return Checkpoint::Failed { reason: "expected one outcome per pushed ref".into() };
    }
    let held = |push: &PushRef| listed.iter().find(|(_, name)| *name == push.refname).map(|(id, _)| id);
    let remote_id = pushes.first().and_then(held).cloned();
    let moved = outcomes.iter().find_map(|outcome| match outcome {
        PushOutcome::Refused(lease @ (PushRefusal::StaleLease | PushRefusal::NonFastForward)) => Some(lease.clone()),
        _ => None,
    });
    match moved.or_else(|| push_refusal(pushes, outcomes).map(|(_, refusal)| refusal)) {
        Some(PushRefusal::StaleLease | PushRefusal::NonFastForward) => Checkpoint::Diverged { remote_id, missing_here: false },
        Some(PushRefusal::Hook) => Checkpoint::RemoteRefused { why: "a hook on the remote refused it".into() },
        Some(PushRefusal::Other(why)) => Checkpoint::RemoteRefused { why },
        None if pushes.iter().all(|push| held(push) == push.new.as_ref()) => Checkpoint::Pushed {
            id: tip.clone(), kept: pushes.get(1).map(|push| push.refname.clone()),
        },
        None => Checkpoint::NotVerified { remote_id },
    }
}
