use crate::landing::LandingState;
use wuji_types::Oid;

pub(crate) fn landing_resolutions(state: &LandingState) -> Vec<(String, Oid)> {
    state
        .members()
        .filter_map(|member| {
            member.resolution.as_ref().map(|resolution| (member.change_id.to_string(), resolution.commit.clone()))
        })
        .collect()
}
