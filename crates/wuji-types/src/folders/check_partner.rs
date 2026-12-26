use super::{request_branch, zone_branch, PlanError, RequestPartner};

pub fn check_partner(p: &RequestPartner) -> Result<(), PlanError> {
    zone_branch(&p.zone)?;
    if let Some(request) = &p.request {
        request_branch(&p.zone, request)?;
    }
    Ok(())
}
