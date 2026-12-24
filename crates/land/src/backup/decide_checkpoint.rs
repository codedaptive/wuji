use super::Checkpoint;
use wuji_types::{Oid, PushLease, PushRef};

pub(crate) fn decide_checkpoint(
    refname: &str,
    tip: &Oid,
    remote_id: Option<&Oid>,
    ancestor: bool,
    verified: Option<&Oid>,
    present: bool,
    kept: Option<(&str, bool)>,
) -> Result<Vec<PushRef>, Checkpoint> {
    let branch = |lease| PushRef { refname: refname.into(), new: Some(tip.clone()), lease };
    let Some(id) = remote_id else {
        return Ok(vec![branch(PushLease::Absent)]);
    };
    if id == tip {
        return Err(Checkpoint::AlreadyThere { id: tip.clone() });
    }
    let mut pushes = vec![branch(PushLease::At(id.clone()))];
    if ancestor {
        return Ok(pushes);
    }
    let diverged = |missing_here| Checkpoint::Diverged { remote_id: Some(id.clone()), missing_here };
    let last = verified == Some(id);
    if last && !present {
        return Err(diverged(true));
    }
    let Some((name, held)) = kept.filter(|_| last) else {
        return Err(diverged(false));
    };
    if !held {
        pushes.push(PushRef { refname: name.into(), new: Some(id.clone()), lease: PushLease::Absent });
    }
    Ok(pushes)
}
