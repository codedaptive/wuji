//! kept_refs: the refs a drop creates to keep what removing the folder would lose (SPEC-folders WO-folders-5 "Drop").

use gitio::Oid;

use crate::plan::{dropped_ref, PlanError};

/// The refs to create, as (full name, commit), under dropped_ref(`zone`, `request`, `op_id`, leaf): leaf `branch` at
/// `tip` when the branch is not `joined`; leaf `snapshot` at `snap_tip` when the folder is `present`, not `saved` and
/// has a snapshot ref. The branch comes first. Empty when nothing needs keeping. Err is dropped_ref's refusal of the
/// zone or request name.
#[allow(clippy::too_many_arguments)] // the names, the three facts that decide, and the two commits, each distinct
pub(crate) fn kept_refs(
    zone: &str,
    request: &str,
    op_id: &str,
    joined: bool,
    present: bool,
    saved: bool,
    tip: &Oid,
    snap_tip: Option<&Oid>,
) -> Result<Vec<(String, Oid)>, PlanError> {
    let mut kept = Vec::new();
    if !joined {
        kept.push((dropped_ref(zone, request, op_id, "branch")?, tip.clone()));
    }
    if let (true, false, Some(snap)) = (present, saved, snap_tip) {
        kept.push((dropped_ref(zone, request, op_id, "snapshot")?, snap.clone()));
    }
    Ok(kept)
}
