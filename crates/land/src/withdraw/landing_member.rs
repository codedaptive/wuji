//! landing_member: the member of the landing in flight, earlier or newest, whose squash is a given commit.
//! landing_member_tests covers every case; decide_withdraw asks it, covered through withdraw by the withdraw_zit tests
//! the_squash_in_the_landing_state_is_refused_and_moves_nothing and an_earlier_batch_member_cannot_be_withdrawn.

use crate::landing::{LandingMember, LandingState};
use gitio::Oid;

/// The member of `state`, earlier or newest, whose squash is `commit`; None without a state or when no member's is.
pub(crate) fn landing_member<'a>(state: Option<&'a LandingState>, commit: &Oid) -> Option<&'a LandingMember> {
    state.and_then(|state| state.members().find(|member| member.squash == *commit))
}
