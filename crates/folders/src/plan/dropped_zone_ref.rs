use super::DROPPED_REF_PREFIX;
use wuji_types::{PlanError, check_name};

pub(crate) fn dropped_zone_ref(zone: &str, op_id: &str, leaf: &str) -> Result<String, PlanError> {
    check_name("zone", zone)?;
    Ok(format!("{DROPPED_REF_PREFIX}zone/{zone}/{op_id}/{leaf}"))
}
