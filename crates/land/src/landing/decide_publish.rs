//! decide_publish: which step publish_with_gate takes, from push on or off, this publish's push intent, the remote and
//! local origin tips, the landing state, and the remote's judged stand with whether to catch it up.
//! decide_publish_tests covers every branch.

use crate::landing::{LandingState, PublishStep, PushIntentState, RemoteStand};
use gitio::Oid;

/// With expected = the state's origin_at_start and new = its newest member's integration, in order: no state:
/// Nothing. Push off with `intent` Open: PushOpen naming it (a push-on run was killed between its steps; only a
/// push-on publish reads the remote and closes it). `local` at new: Cleanup (step 2's origin op ran; the squash refs'
/// removal or the state's did not). `local` anywhere but expected: BackOut onto it (push on: a publish that found the
/// remote moved was killed after fast-forwarding the local origin; push off: the local origin moved without us).
/// `local` at expected with push off: Advance, step 2 without the remote. `local` at expected with push on, by
/// `remote`: at new, Advance (a publish killed between step 1 and step 2: the push is skipped); at expected, Push;
/// elsewhere or absent, `stand` decides when given (judge_remote's answer): Behind with `catch_up`, CatchUp { found };
/// Behind without it, or Diverged, Stood(stand). With no `stand`: elsewhere, FetchOrigin; absent, RemoteMissing.
/// With push on `intent` never changes the answer. `remote` and `stand` are read only on the push-on, `local` at
/// expected branch, so publish_with_gate passes None on the others; with push off they never change the answer.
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
