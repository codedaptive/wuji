use crate::landing::LandingState;
use crate::withdraw::WithdrawError;
use wuji_types::Oid;

pub(crate) fn decide_withdraw(
    zone: &str,
    commit: &Oid,
    origin: &Oid,
    in_origin: bool,
    state: Option<&LandingState>,
) -> Result<(), WithdrawError> {
    if in_origin {
        return Err(WithdrawError::Published { zone: zone.to_string(), commit: commit.clone(), origin: origin.clone() });
    }
    match state.and_then(|state| state.member(commit)) {
        Some(member) => Err(WithdrawError::Landing {
            zone: zone.to_string(),
            commit: commit.clone(),
            change_id: member.change_id.clone(),
        }),
        None => Ok(()),
    }
}
