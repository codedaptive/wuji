use crate::landing::{LandingState, PublishStep, PushIntentState, RemoteStand};
use wuji_types::Oid;

pub(crate) fn decide_publish(
    push: bool,
    intent: &PushIntentState,
    remote: Option<&Oid>,
    local: &Oid,
    state: Option<&LandingState>,
    stand: Option<&RemoteStand>,
    catch_up: bool,
) -> PublishStep {
    let Some(state) = state else {
        return PublishStep::Nothing;
    };
    if let (false, PushIntentState::Open { op_id }) = (push, intent) {
        return PublishStep::PushOpen { op_id: op_id.clone() };
    }
    if local == &state.newest.integration {
        return PublishStep::Cleanup;
    }
    if local != &state.origin_at_start {
        return PublishStep::BackOut { onto: local.clone() };
    }
    if !push {
        return PublishStep::Advance;
    }
    match (remote, stand) {
        (Some(remote), _) if remote == &state.newest.integration => PublishStep::Advance,
        (Some(remote), _) if remote == &state.origin_at_start => PublishStep::Push,
        (_, Some(RemoteStand::Behind { found })) if catch_up => PublishStep::CatchUp { found: found.clone() },
        (_, Some(stand)) => PublishStep::Stood(stand.clone()),
        (None, None) => PublishStep::RemoteMissing,
        (Some(_), None) => PublishStep::FetchOrigin,
    }
}
