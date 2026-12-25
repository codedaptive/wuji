use super::PromotePlan;
use wuji_types::{Oid, PromoteError, Promoted};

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
    let push = !remote_holds;
    let move_local = !local_holds;
    let answer = match (move_local, push) {
        (true, _) => Promoted::Moved { from: old.cloned(), to: to.clone(), pushed: push },
        (false, true) => Promoted::Pushed { from: found.cloned(), to: to.clone() },
        (false, false) => Promoted::Held { to: to.clone() },
    };
    Ok(PromotePlan { push, move_local, answer })
}
