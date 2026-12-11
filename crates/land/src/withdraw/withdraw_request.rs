use crate::squash::{request_squash_ref, LandRefs};
use crate::withdraw::{withdraw_ref, WithdrawAnswer, WithdrawError};
use gitio::Git;

pub fn withdraw_request(
    git: &Git,
    refs: &LandRefs,
    zone: &str,
    request: &str,
    actor: &str,
) -> Result<WithdrawAnswer, WithdrawError> {
    withdraw_ref(git, refs, zone, &request_squash_ref(zone, request), actor)
}
