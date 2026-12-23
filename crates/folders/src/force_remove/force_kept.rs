use wuji_types::Oid;

use crate::drop_request::{kept_refs, KeepFacts};
use crate::plan::{dropped_ref, dropped_zone_ref, PlanError};

pub(super) fn force_kept(
    zone: &str,
    request: Option<&str>,
    op_id: &str,
    present: bool,
    saved: bool,
    differs: bool,
    tips: (Option<&Oid>, Option<&Oid>),
) -> Result<Vec<(String, Oid)>, PlanError> {
    match (request, tips.0, tips.1) {
        (Some(name), Some(tip), snap) => kept_refs(
            zone, name, op_id, KeepFacts { joined: false, present, saved, snap_differs: differs }, tip, snap,
        ),
        (None, Some(tip), _) => Ok(vec![(dropped_zone_ref(zone, op_id, "branch")?, tip.clone())]),
        (Some(name), None, Some(snap)) if !present || !saved => {
            Ok(vec![(dropped_ref(zone, name, op_id, "snapshot")?, snap.clone())])
        }
        _ => Ok(Vec::new()),
    }
}
