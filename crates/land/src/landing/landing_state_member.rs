//! LandingState::member: the member of the landing in flight, earlier or newest, whose squash is a given commit.
//! landing_state_member_tests covers it; its callers are decide_withdraw and check_squash_out.

use crate::landing::{LandingMember, LandingState};
use gitio::Oid;

impl LandingState {
    /// The member, earlier or newest, whose squash is `commit`; None when no member's is.
    pub(crate) fn member(&self, commit: &Oid) -> Option<&LandingMember> {
        self.members().find(|m| m.squash == *commit)
    }
}
