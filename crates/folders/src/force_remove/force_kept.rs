use wuji_types::{Oid, PlanError};

use crate::plan::{kept_ref, KeptOwner};

pub(super) fn force_kept(
    owner: &KeptOwner,
    op_id: &str,
    tips: (Option<&Oid>, Option<&Oid>),
) -> Result<Vec<(String, Oid)>, PlanError> {
    let (tip, snap) = tips;
    let mut kept = Vec::new();
    if let Some(tip) = tip {
        kept.push((kept_ref(owner, op_id, "branch")?, tip.clone()));
    }
    if let Some(snap) = snap {
        kept.push((kept_ref(owner, op_id, "snapshot")?, snap.clone()));
    }
    Ok(kept)
}
