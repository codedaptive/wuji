use wuji_types::PlanError;

use super::{dropped_ref, dropped_zone_ref, KeptOwner, KEPT_REF_PREFIX};

pub(crate) fn kept_ref(owner: &KeptOwner, op_id: &str, leaf: &str) -> Result<String, PlanError> {
    match owner {
        KeptOwner::Request { zone, request } => dropped_ref(zone, request, op_id, leaf),
        KeptOwner::Zone { zone } => dropped_zone_ref(zone, op_id, leaf),
        KeptOwner::Checkout { branch } => {
            let name = branch.strip_prefix("refs/heads/").filter(|name| !name.is_empty()).ok_or_else(|| PlanError {
                reason: format!("the checkout branch {branch} is not a refs/heads/ branch"),
            })?;
            Ok(format!("{KEPT_REF_PREFIX}{name}/{op_id}/{leaf}"))
        }
    }
}
