use crate::landing::{
    apply_land_op, decide_landing, landing_name, landing_target_for, read_landing_state, resolve_landing_state,
    squash_zone, write_landing_state, zone_in_batch, BatchLandAnswer, LandError, LandingMember, LandingState,
    LandingStep, LandingTarget, Resolution,
};
use crate::squash::{read_tip, LandRefs, Squash};
use std::ops::ControlFlow;
use wuji_api::{FileSystem, GitHistory, GitObjects, GitRefs, GitRepo, JoinOps, LogOps};
use wuji_types::{Oid, Receipts, Settled};

#[allow(clippy::too_many_arguments)]
pub(crate) fn land_batch_with_target<
    G: ?Sized + GitRepo + GitRefs + GitObjects + GitHistory,
    L: ?Sized + LogOps,
    J: ?Sized + JoinOps,
    A: From<BatchLandAnswer>,
    R,
>(
    git: &G,
    log: &L,
    join: &J,
    fs: &dyn FileSystem,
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
    let state = read_landing_state(fs, &common)
        .map_err(LandError::State)?
        .map(|state| resolve_landing_state(state, &integration));
    let integration_behind_origin = integration != origin
        && state.as_ref().is_none_or(|state| {
            state.earlier.is_empty() && state.origin_at_start == origin && state.newest.squash == squash.commit
        })
        && git.is_ancestor(&integration, &origin).map_err(LandError::Git)?;
    let step = decide_landing(&origin, &integration, state.as_ref(), &squash.commit, integration_behind_origin);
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
            apply_land_op(git, log, &integration_ref, &from, &to, &squash.change_id, actor, resolution.as_ref())?;
            return unsettled(BatchLandAnswer::Landed { integration: to });
        }
        (LandingStep::Fresh, _) => {
            let joined = land_onto(git, join, &origin, origin.clone(), Vec::new(), squash, receipts, target)?;
            (integration.clone(), joined)
        }
        (LandingStep::Append { onto }, Some(state)) => {
            let joined = append(git, join, &onto, state, squash, receipts, target)?;
            (onto, joined)
        }
        (LandingStep::NoState | LandingStep::Append { .. }, _) => {
            return Err(LandError::NoLandingState { origin, integration })
        }
    };
    let state = match joined {
        ControlFlow::Continue(state) => state,
        ControlFlow::Break(answer) => return Ok(Ok(Settled { answer, settled })),
    };
    write_landing_state(fs, &common, &state).map_err(LandError::State)?;
    let LandingMember { integration: to, resolution, .. } = state.newest;
    apply_land_op(git, log, &integration_ref, &from, &to, &squash.change_id, actor, resolution.as_ref())?;
    Ok(Ok(Settled { answer: A::from(BatchLandAnswer::Landed { integration: to }), settled }))
}

fn append<A: From<BatchLandAnswer>, G: ?Sized + GitRefs + GitObjects + GitHistory, J: ?Sized + JoinOps>(
    git: &G,
    join: &J,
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
    land_onto(git, join, onto, state.origin_at_start, earlier, squash, receipts, target)
}

#[allow(clippy::too_many_arguments)]
fn land_onto<A, G: ?Sized + GitRefs + GitObjects + GitHistory, J: ?Sized + JoinOps>(
    git: &G,
    join: &J,
    onto: &Oid,
    origin_at_start: Oid,
    earlier: Vec<LandingMember>,
    squash: &Squash,
    receipts: &Receipts,
    target: impl FnOnce(&Oid, &str, LandingTarget) -> Result<ControlFlow<A, (Oid, Option<Resolution>)>, LandError>,
) -> Result<Settled<ControlFlow<A, LandingState>>, LandError> {
    let (Settled { answer: landing, settled }, zone, request) = landing_target_for(git, join, onto, squash, receipts)?;
    let (integration, resolution) = match target(onto, &landing_name(&zone, request.as_deref()), landing)? {
        ControlFlow::Continue(landed) => landed,
        ControlFlow::Break(answer) => return Ok(Settled { answer: ControlFlow::Break(answer), settled }),
    };
    let newest = LandingMember {
        change_id: squash.change_id.clone(),
        zone,
        request,
        squash: squash.commit.clone(),
        integration,
        resolution,
    };
    let state = LandingState { origin_at_start, earlier, newest, pending: None };
    Ok(Settled { answer: ControlFlow::Continue(state), settled })
}
