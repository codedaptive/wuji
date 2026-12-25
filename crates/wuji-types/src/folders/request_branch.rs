use super::{check_name, PlanError};

pub fn request_branch(zone: &str, request: &str) -> Result<String, PlanError> {
    check_name("zone", zone)?;
    check_name("request", request)?;
    Ok(format!("req/{zone}/{request}"))
}
