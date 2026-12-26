use crate::{check_name, PlanError};

pub fn attempt_branch(zone: &str, request: &str, k: u32) -> Result<String, PlanError> {
    check_name("zone", zone)?;
    check_name("request", request)?;
    if k == 0 {
        return Err(PlanError {
            reason: "attempt number 0; attempts are numbered from 1".to_string(),
        });
    }
    Ok(format!("try/{zone}/{request}/{k}"))
}
