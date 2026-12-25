use wuji_types::{Oid, PlanError};

use crate::plan::{dropped_ref, dropped_zone_ref};

pub(super) fn force_kept(
    zone: &str,
    request: Option<&str>,
    op_id: &str,
    tips: (Option<&Oid>, Option<&Oid>),
) -> Result<Vec<(String, Oid)>, PlanError> {
    let (tip, snap) = tips;
    let Some(name) = request else {
        return Ok(match tip {
            Some(tip) => vec![(dropped_zone_ref(zone, op_id, "branch")?, tip.clone())],
            None => Vec::new(),
        });
    };
    let mut kept = Vec::new();
    if let Some(tip) = tip {
        kept.push((dropped_ref(zone, name, op_id, "branch")?, tip.clone()));
    }
    if let Some(snap) = snap {
        kept.push((dropped_ref(zone, name, op_id, "snapshot")?, snap.clone()));
    }
    Ok(kept)
}
