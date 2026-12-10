//! kept_refs: the refs a drop creates to keep what removing the folder would lose (SPEC-folders WO-folders-5 "Drop").

use gitio::Oid;

use crate::plan::{dropped_ref, PlanError};

/// The refs to create, as (full name, commit), under dropped_ref(`zone`, `request`, `op_id`, leaf): leaf `branch` at
/// `tip` when the branch is not `joined`; leaf `snapshot` at `snap_tip` when the folder has a snapshot ref and is
/// either `present` and not `saved`, or gone with `snap_differs` (the snapshot's tree differs from the tip's;
/// read only for a gone folder). The branch comes first. Empty when nothing needs keeping. Err is dropped_ref's
/// refusal of the zone or request name.
#[allow(clippy::too_many_arguments)] // the names, the four facts that decide, and the two commits, each distinct
pub(crate) fn kept_refs(
    zone: &str,
    request: &str,
    op_id: &str,
    joined: bool,
    present: bool,
    saved: bool,
    snap_differs: bool,
    tip: &Oid,
    snap_tip: Option<&Oid>,
) -> Result<Vec<(String, Oid)>, PlanError> {
    let mut kept = Vec::new();
    if !joined {
        kept.push((dropped_ref(zone, request, op_id, "branch")?, tip.clone()));
    }
    let keep_snapshot = if present { !saved } else { snap_differs };
    if let (true, Some(snap)) = (keep_snapshot, snap_tip) {
        kept.push((dropped_ref(zone, request, op_id, "snapshot")?, snap.clone()));
    }
    Ok(kept)
}
