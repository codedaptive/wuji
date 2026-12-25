use wuji_types::{PlanError, RequestPartner, request_branch, zone_branch};

/// Refuses a partner whose zone name zone_branch refuses, or, for a request partner, whose zone and request names
/// request_branch refuses; the refusal names the bad name.
pub(crate) fn check_partner(p: &RequestPartner) -> Result<(), PlanError> {
    zone_branch(&p.zone)?;
    if let Some(request) = &p.request {
        request_branch(&p.zone, request)?;
    }
    Ok(())
}
