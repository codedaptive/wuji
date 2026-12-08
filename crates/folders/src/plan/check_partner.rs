//! The names a partner holds, checked as branch name parts.

use super::{request_branch, zone_branch, PlanError};
use crate::record::RequestPartner;

/// Refuses a partner whose zone name zone_branch refuses, or, for a request partner, whose zone and request names
/// request_branch refuses; the refusal names the bad name.
pub(crate) fn check_partner(p: &RequestPartner) -> Result<(), PlanError> {
    zone_branch(&p.zone)?;
    if let Some(request) = &p.request {
        request_branch(&p.zone, request)?;
    }
    Ok(())
}
