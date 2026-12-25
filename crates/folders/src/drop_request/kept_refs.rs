use wuji_types::{Oid, PlanError};

use super::KeepFacts;
use crate::plan::dropped_ref;

pub(crate) fn kept_refs(
    zone: &str,
    request: &str,
    op_id: &str,
    facts: KeepFacts,
    tip: &Oid,
    snap_tip: Option<&Oid>,
) -> Result<Vec<(String, Oid)>, PlanError> {
    let mut kept = Vec::new();
    if !facts.joined {
        kept.push((dropped_ref(zone, request, op_id, "branch")?, tip.clone()));
    }
    let keep_snapshot = if facts.present { !facts.saved } else { facts.snap_differs };
    if let (true, Some(snap)) = (keep_snapshot, snap_tip) {
        kept.push((dropped_ref(zone, request, op_id, "snapshot")?, snap.clone()));
    }
    Ok(kept)
}
