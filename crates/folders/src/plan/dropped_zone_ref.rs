use super::{check_name, PlanError, DROPPED_REF_PREFIX};

pub(crate) fn dropped_zone_ref(zone: &str, op_id: &str, leaf: &str) -> Result<String, PlanError> {
    check_name("zone", zone)?;
    Ok(format!("{DROPPED_REF_PREFIX}zone/{zone}/{op_id}/{leaf}"))
}
