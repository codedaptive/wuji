use super::{PromoteError, PromotePlan};
use gitio::Oid;

pub(super) fn decide_promote(
    old: Option<&Oid>,
    found: Option<&Oid>,
    to: &Oid,
    local_holds: bool,
    local_behind: bool,
    remote_holds: bool,
    remote_behind: bool,
) -> Result<PromotePlan, PromoteError> {
    if let Some(tip) = old.filter(|_| !local_holds && !local_behind) {
        return Err(PromoteError::NotForward { found: tip.clone(), to: to.clone() });
    }
    if let Some(tip) = found.filter(|_| !remote_holds && !remote_behind) {
        return Err(PromoteError::RemoteDiverged { found: tip.clone(), to: to.clone() });
    }
    Ok(PromotePlan { push: !remote_holds, move_local: !local_holds })
}
