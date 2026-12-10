//! land_batch_with_target: landing's steps, with a gate that may refuse a new landing before anything is written and
//! a step that turns a new landing's target into the commit integration moves to. It takes no lock: the caller holds
//! `land` and has run recover. The reviewed squash commit is never rewritten.
//! No unit test: it runs git, reads and writes the landing state and writes the op log; decide_landing_tests,
//! zone_in_batch_tests, is_fast_forward_tests and landing_applied_tests cover its decisions.
//! Covered through land_batch_with by the landing_zit tests in landing.rs, batch.rs, backing_out.rs, hooks.rs,
//! kills.rs, evidence.rs and receipts.rs, and through land_batch_checked_with_resolution by those in resolution.rs.

use crate::landing::{
    apply_land_op, decide_landing, landing_target_for, read_landing_state, resolve_landing_state, squash_zone,
    write_landing_state, zone_in_batch, BatchLandAnswer, LandError, LandingMember, LandingState, LandingStep,
    LandingTarget, Resolution,
};
use crate::squash::{read_tip, LandRefs, Squash};
use gitio::{Git, Oid};
use join::{Receipts, Settled};
use std::ops::ControlFlow;

/// Reads the origin and integration tips and the landing state, resolved against the integration tip
/// (resolve_landing_state), and acts on decide_landing: Landed (a repeat, answering that member's integration) and
/// Busy move nothing; NoState is refused as NoLandingState; Resume moves integration from the point before the
/// newest member to the state's commit, its op carrying the newest member's resolution (apply_land_op). Fresh and
/// Append (with a state) first ask `gate` about the squash commit: Break(refusal) answers Err(refusal) with nothing
/// written. Then Fresh lands the squash onto origin as a new batch of one. Append answers ZoneInBatch, with nothing
/// written, when a member already holds the zone in the squash's Wuji-Zone trailer (NoZone without one); else it
/// lands the squash onto the batch tip as the batch's newest member. Landing onto a commit builds its target
/// (landing_target_for, the conflicted paths `receipts` matches settled to that commit's side) and hands it to
/// `target` with that commit and the zone: Break(answer) answers it and writes no state and no op, so the batch is
/// untouched; Continue((commit, resolution)) writes the landing state with the new member at `commit`, carrying
/// `resolution`, then one `land` op moves integration from the commit it was decided on to `commit`: Landed.
/// `settled` names the paths the landing merge settled for a new landing's answer, and is empty otherwise.
pub(crate) fn land_batch_with_target<A: From<BatchLandAnswer>, R>(
    git: &Git,
    refs: &LandRefs,
    squash: &Squash,
    actor: &str,
    receipts: &Receipts,
    gate: impl Fn(&Oid) -> Result<ControlFlow<R>, LandError>,
    target: impl FnOnce(&Oid, &str, LandingTarget) -> Result<ControlFlow<A, (Oid, Option<Resolution>)>, LandError>,
) -> Result<Result<Settled<A>, R>, LandError> {
    let origin = read_tip(git, &format!("refs/heads/{}", refs.origin_branch)).map_err(LandError::Squash)?;
    let integration_ref = format!("refs/heads/{}", refs.integration_branch);
    let integration = read_tip(git, &integration_ref).map_err(LandError::Squash)?;
    let common = git.common_dir().map_err(LandError::Git)?;
    let state = read_landing_state(&common)
        .map_err(LandError::State)?
        .map(|state| resolve_landing_state(state, &integration));
    let step = decide_landing(&origin, &integration, state.as_ref(), &squash.commit);
    if matches!((&step, &state), (LandingStep::Fresh, _) | (LandingStep::Append { .. }, Some(_))) {
        if let ControlFlow::Break(refusal) = gate(&squash.commit)? {
            return Ok(Err(refusal));
        }
    }
    let unsettled = |answer| Ok(Ok(Settled { answer: A::from(answer), settled: Vec::new() }));
    let (from, Settled { answer: joined, settled }) = match (step, state) {
        (LandingStep::Landed(integration), _) => return unsettled(BatchLandAnswer::Landed { integration }),
        (LandingStep::Busy(change_id), _) => return unsettled(BatchLandAnswer::Busy { change_id }),
        (LandingStep::Resume { from, to }, state) => {
            let resolution = state.and_then(|state| state.newest.resolution);
            apply_land_op(git, &common, &integration_ref, &from, &to, &squash.change_id, actor, resolution.as_ref())?;
            return unsettled(BatchLandAnswer::Landed { integration: to });
        }
        (LandingStep::Fresh, _) => {
            (origin.clone(), join(git, &origin, origin.clone(), Vec::new(), squash, receipts, target)?)
        }
        (LandingStep::Append { onto }, Some(state)) => {
            let joined = append(git, &onto, state, squash, receipts, target)?;
            (onto, joined)
        }
        // decide_landing answers Append only with a state.
        (LandingStep::NoState | LandingStep::Append { .. }, _) => {
            return Err(LandError::NoLandingState { origin, integration })
        }
    };
    let state = match joined {
        ControlFlow::Continue(state) => state,
        ControlFlow::Break(answer) => return Ok(Ok(Settled { answer, settled })),
    };
    write_landing_state(&common, &state).map_err(LandError::State)?;
    let LandingMember { integration: to, resolution, .. } = state.newest;
    apply_land_op(git, &common, &integration_ref, &from, &to, &squash.change_id, actor, resolution.as_ref())?;
    Ok(Ok(Settled { answer: A::from(BatchLandAnswer::Landed { integration: to }), settled }))
}

/// Appends the squash to `state`'s batch onto its tip `onto`: Break(ZoneInBatch), with nothing settled, when a
/// member already holds the squash's zone; else as join, with the batch's members kept before the new one.
fn append<A: From<BatchLandAnswer>>(
    git: &Git,
    onto: &Oid,
    state: LandingState,
    squash: &Squash,
    receipts: &Receipts,
    target: impl FnOnce(&Oid, &str, LandingTarget) -> Result<ControlFlow<A, (Oid, Option<Resolution>)>, LandError>,
) -> Result<Settled<ControlFlow<A, LandingState>>, LandError> {
    let zone = squash_zone(git, squash)?;
    if let Some(member) = zone_in_batch(&state, &zone) {
        let answer = BatchLandAnswer::ZoneInBatch { zone, change_id: member.change_id.clone() };
        return Ok(Settled { answer: ControlFlow::Break(A::from(answer)), settled: Vec::new() });
    }
    let earlier = state.members().cloned().collect();
    join(git, onto, state.origin_at_start, earlier, squash, receipts, target)
}

/// Builds the target of landing the squash onto `onto` (landing_target_for, settling `receipts` to `onto`'s side),
/// beside the paths it settled, and asks `target` for the commit it lands at. Break: that answer, with nothing
/// written. Continue: the landing state to write, `origin_at_start` and `earlier` then the squash as the newest
/// member at that commit with that resolution.
fn join<A>(
    git: &Git,
    onto: &Oid,
    origin_at_start: Oid,
    earlier: Vec<LandingMember>,
    squash: &Squash,
    receipts: &Receipts,
    target: impl FnOnce(&Oid, &str, LandingTarget) -> Result<ControlFlow<A, (Oid, Option<Resolution>)>, LandError>,
) -> Result<Settled<ControlFlow<A, LandingState>>, LandError> {
    let (Settled { answer: landing, settled }, zone) = landing_target_for(git, onto, squash, receipts)?;
    let (integration, resolution) = match target(onto, &zone, landing)? {
        ControlFlow::Continue(landed) => landed,
        ControlFlow::Break(answer) => return Ok(Settled { answer: ControlFlow::Break(answer), settled }),
    };
    let newest =
        LandingMember { change_id: squash.change_id.clone(), zone, squash: squash.commit.clone(), integration, resolution };
    let state = LandingState { origin_at_start, earlier, newest, pending: None };
    Ok(Settled { answer: ControlFlow::Continue(state), settled })
}
