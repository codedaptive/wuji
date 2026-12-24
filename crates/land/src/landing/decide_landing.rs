use crate::landing::{LandingState, LandingStep};
use wuji_types::Oid;

pub(crate) fn decide_landing(
    origin: &Oid,
    integration: &Oid,
    state: Option<&LandingState>,
    squash: &Oid,
    integration_behind_origin: bool,
) -> LandingStep {
    let Some(state) = state else {
        return if integration == origin || integration_behind_origin {
            LandingStep::Fresh
        } else {
            LandingStep::NoState
        };
    };
    let at_tip = integration == &state.newest.integration;
    if let Some(member) = state.members().find(|member| &member.squash == squash).filter(|_| at_tip) {
        return LandingStep::Landed(member.integration.clone());
    }
    if &state.newest.squash == squash && before_newest(state, origin, integration, integration_behind_origin) {
        return LandingStep::Resume { from: integration.clone(), to: state.newest.integration.clone() };
    }
    if at_tip && integration != origin {
        return LandingStep::Append { onto: integration.clone() };
    }
    if integration == origin {
        return LandingStep::Fresh;
    }
    LandingStep::Busy(state.newest.change_id.clone())
}

fn before_newest(state: &LandingState, origin: &Oid, integration: &Oid, integration_behind_origin: bool) -> bool {
    match state.earlier.last() {
        Some(member) => &member.integration == integration,
        None => &state.origin_at_start == origin && (integration == origin || integration_behind_origin),
    }
}
