use crate::landing::{LandingMember, LandingState};
use wuji_types::Oid;

pub(crate) fn resolve_landing_state(state: LandingState, integration: &Oid) -> LandingState {
    match state.pending {
        Some(pending) if &pending == integration => LandingState {
            newest: LandingMember { integration: pending, ..state.newest },
            pending: None,
            ..state
        },
        _ => LandingState { pending: None, ..state },
    }
}
