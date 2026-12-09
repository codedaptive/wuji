//! backup_op: the op a backup push runs inside, so WUJI_OP rides on the push.
//! backup_op_tests cover it.

use crate::backup::BackupError;
use gitio::{Oid, PushLease, PushRef};
use oplog::{Op, RefMove};

/// Kind `land-backup`. Its moves name each backup ref `pushes` sets or deletes on the remote, in push order, so a later
/// backup can settle a leftover intent from what the remote holds (backup_intent_closes); the guard's pre-push lets the
/// backup namespace through without reading them. A move's `old` is the lease's listed value (None for Absent or
/// Unleased); its `new` is the value pushed, or for a delete git's null id (all zeros), which RefMove carries as a
/// delete. The key is `land-backup:<host>:<op_id>`: it carries the op id so each backup run is its own op, because an
/// earlier done backup must never answer a later one. The reason names the host's backup namespace. Git is returned
/// only if Oid::parse refuses the all-zero id.
pub(crate) fn backup_op(
    host: &str,
    op_id: String,
    actor: &str,
    at: u64,
    pushes: &[PushRef],
) -> Result<Op, BackupError> {
    let null = Oid::parse("0000000000000000000000000000000000000000").map_err(BackupError::Git)?;
    let moves = pushes
        .iter()
        .map(|push| RefMove {
            refname: push.refname.clone(),
            old: match &push.lease {
                PushLease::At(oid) => Some(oid.clone()),
                PushLease::Absent | PushLease::Unleased => None,
            },
            new: push.new.clone().unwrap_or_else(|| null.clone()),
        })
        .collect();
    Ok(Op {
        // Before op_id, which the next field moves.
        key: format!("land-backup:{host}:{op_id}"),
        op_id,
        kind: "land-backup".to_string(),
        actor: actor.to_string(),
        reason: format!("backup pushes in-flight refs to refs/wuji-backup/{host}/ on the remote"),
        at,
        moves,
    })
}
