use wuji_types::{Oid, PlanError};

use super::KeepFacts;
use crate::plan::{kept_ref, KeptOwner};

pub(crate) fn kept_refs(
    owner: &KeptOwner,
    op_id: &str,
    facts: KeepFacts,
    tip: &Oid,
    snap_tip: Option<&Oid>,
) -> Result<Vec<(String, Oid)>, PlanError> {
    let mut kept = Vec::new();
    if !facts.joined {
        kept.push((kept_ref(owner, op_id, "branch")?, tip.clone()));
    }
    let keep_snapshot = if facts.present { !facts.saved } else { facts.snap_differs };
    if let (true, Some(snap)) = (keep_snapshot, snap_tip) {
        kept.push((kept_ref(owner, op_id, "snapshot")?, snap.clone()));
    }
    Ok(kept)
}
