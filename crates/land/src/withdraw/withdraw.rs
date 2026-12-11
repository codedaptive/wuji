use crate::squash::{squash_ref, LandRefs};
use crate::withdraw::{withdraw_ref, WithdrawAnswer, WithdrawError};
use gitio::Git;

pub fn withdraw(git: &Git, refs: &LandRefs, zone: &str, actor: &str) -> Result<WithdrawAnswer, WithdrawError> {
    withdraw_ref(git, refs, zone, &squash_ref(zone), actor)
}
