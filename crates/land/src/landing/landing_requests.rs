use crate::landing::LandingState;
use wuji_types::LandingRequest;

pub(crate) fn landing_requests(state: &LandingState) -> Vec<LandingRequest> {
    state
        .members()
        .filter_map(|member| {
            let request = member.request.clone()?;
            Some((member.change_id.as_str().to_string(), member.zone.clone(), request))
        })
        .collect()
}
