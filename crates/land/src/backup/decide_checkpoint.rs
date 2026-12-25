use wuji_types::{BranchPush, Oid, PushLease, PushRef};

pub(crate) fn decide_checkpoint(
    refname: &str,
    tip: &Oid,
    remote_id: Option<&Oid>,
    (behind, ahead): (bool, bool),
    verified: Option<&Oid>,
    present: bool,
    kept: Option<(&str, bool)>,
) -> Result<Vec<PushRef>, BranchPush> {
    let branch = |lease| PushRef { refname: refname.into(), new: Some(tip.clone()), lease };
    let Some(id) = remote_id else {
        return Ok(vec![branch(PushLease::Absent)]);
    };
    if id == tip {
        return Err(BranchPush::AlreadyThere { id: tip.clone() });
    }
    let mut pushes = vec![branch(PushLease::At(id.clone()))];
    if behind {
        return Ok(pushes);
    }
    let diverged = |missing_here| BranchPush::Diverged { remote_id: Some(id.clone()), missing_here };
    let Some((name, held)) = kept else {
        return Err(if ahead { BranchPush::RemoteAhead { remote_id: id.clone() } } else { diverged(false) });
    };
    if verified != Some(id) {
        return Err(diverged(false));
    }
    if !present {
        return Err(diverged(true));
    }
    if !held {
        pushes.push(PushRef { refname: name.into(), new: Some(id.clone()), lease: PushLease::Absent });
    }
    Ok(pushes)
}
