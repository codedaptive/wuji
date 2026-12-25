use super::{check_name, PlanError};

pub fn zone_branch(zone: &str) -> Result<String, PlanError> {
    check_name("zone", zone)?;
    Ok(format!("zone/{zone}"))
}
