use crate::landing::{BackOutStep, LandingState};
use wuji_types::Oid;

pub(crate) fn decide_back_out(
    origin: &Oid,
    integration: &Oid,
    state: Option<&LandingState>,
    origin_descends: bool,
) -> BackOutStep {
    if integration == origin {
        return BackOutStep::Nothing;
    }
    let Some(state) = state else {
        return BackOutStep::NoState;
    };
    let before_newest = state.earlier.last().map(|member| &member.integration);
    if &state.newest.integration == integration || before_newest == Some(integration) {
        return BackOutStep::Revert {
            landed: Box::new(state.clone()),
            onto: if origin_descends && origin != &state.origin_at_start {
                origin.clone()
            } else {
                state.origin_at_start.clone()
            },
        };
    }
    BackOutStep::Elsewhere { expected: state.newest.integration.clone() }
}
