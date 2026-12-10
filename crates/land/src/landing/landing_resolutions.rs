//! landing_resolutions: the landing batch's resolved members and their resolution commits, in landing order.
//! landing_resolutions_tests covers it.

use crate::landing::LandingState;
use gitio::Oid;

/// Each member that landed on a resolution, `earlier` then `newest`, as its change ID's text and its resolution
/// commit; a member landed plainly is left out.
pub(crate) fn landing_resolutions(state: &LandingState) -> Vec<(String, Oid)> {
    state
        .members()
        .filter_map(|member| {
            member.resolution.as_ref().map(|resolution| (member.change_id.to_string(), resolution.commit.clone()))
        })
        .collect()
}
