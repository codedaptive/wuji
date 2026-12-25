use super::{check_name, PlanError, SNAP_REF_PREFIX};

pub fn snap_ref(zone: &str, request: &str) -> Result<String, PlanError> {
    check_name("zone", zone)?;
    check_name("request", request)?;
    Ok(format!("{SNAP_REF_PREFIX}{zone}/{request}"))
}
