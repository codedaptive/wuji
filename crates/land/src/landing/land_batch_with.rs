//! land_batch_with: landing's steps, with a gate that may refuse a new landing before anything is written. It takes
//! no lock: the caller holds `land` and has run recover. The reviewed squash commit is never rewritten.
//! No unit test: it runs git, reads and writes the landing state and writes the op log; decide_landing_tests,
//! zone_in_batch_tests, is_fast_forward_tests and landing_applied_tests cover its decisions.
//! Covered through land_batch_checked and land_batch_checked_settling by the landing_zit tests in landing.rs,
//! batch.rs, backing_out.rs, hooks.rs, kills.rs, evidence.rs and receipts.rs (landing_settles_receipts_to_integration),
//! and commit_files_zit's committing.rs.

use crate::landing::{
    decide_landing, integration_op, landing_applied, landing_target_for, read_landing_state, resolve_landing_state,
    squash_zone, write_landing_state, zone_in_batch, BatchLandAnswer, LandError, LandingMember, LandingState,
    LandingStep, LandingTarget,
};
use crate::squash::{read_tip, LandRefs, Squash};
use gitio::{Git, Oid};
use join::{Receipts, Settled};
use oplog::{apply, new_op_id, unix_now};
use std::ops::ControlFlow;
use std::path::Path;

/// Reads the origin and integration tips and the landing state, resolved against the integration tip
/// (resolve_landing_state), and acts on decide_landing: Landed (a repeat, answering that member's integration) and
/// Busy move nothing; NoState is refused as NoLandingState; Resume moves integration from the point before the
/// newest member to the state's commit. Fresh and Append (with a state) first ask `gate` about the squash commit:
/// Break(refusal) answers Err(refusal) with nothing written. Then Fresh lands the squash onto origin as a new batch
/// of one. Append answers ZoneInBatch, with nothing written, when a member already holds the zone in the squash's
/// Wuji-Zone trailer (NoZone without one); else it lands the squash onto the batch tip as the batch's newest
/// member. Landing onto a commit builds the target (the squash for a fast-forward, else a merge commit named after
/// the zone), the conflicted paths `receipts` matches settled to that commit's side: conflicted answers Conflicted
/// and writes no state and no op, so the batch is untouched; else the landing state with the new member is written,
/// then one `land` op moves integration from the commit it was decided on to the target: Landed. `settled` names
/// the paths the landing merge settled for Landed and Conflicted from Fresh or Append, and is empty otherwise.
pub(crate) fn land_batch_with<R>(
    git: &Git,
    refs: &LandRefs,
    squash: &Squash,
    actor: &str,
    receipts: &Receipts,
    gate: impl Fn(&Oid) -> Result<ControlFlow<R>, LandError>,
) -> Result<Result<Settled<BatchLandAnswer>, R>, LandError> {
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
    let unsettled = |answer| Ok(Ok(Settled { answer, settled: Vec::new() }));
    let (from, Settled { answer: joined, settled }) = match (step, state) {
        (LandingStep::Landed(integration), _) => return unsettled(BatchLandAnswer::Landed { integration }),
        (LandingStep::Busy(change_id), _) => return unsettled(BatchLandAnswer::Busy { change_id }),
        (LandingStep::Resume { from, to }, _) => (from, Settled { answer: ControlFlow::Continue(to), settled: vec![] }),
        (LandingStep::Fresh, _) => {
            let joined = join(git, &common, &origin, origin.clone(), Vec::new(), squash, receipts)?;
            (origin.clone(), joined)
        }
        (LandingStep::Append { onto }, Some(state)) => {
            let joined = append(git, &common, &onto, state, squash, receipts)?;
            (onto, joined)
        }
        // decide_landing answers Append only with a state.
        (LandingStep::NoState | LandingStep::Append { .. }, _) => {
            return Err(LandError::NoLandingState { origin, integration })
        }
    };
    let to = match joined {
        ControlFlow::Continue(to) => to,
        ControlFlow::Break(answer) => return Ok(Ok(Settled { answer, settled })),
    };
    let op = integration_op("land", &integration_ref, &from, &to, &squash.change_id, new_op_id(), actor, unix_now());
    landing_applied(apply(git, &common, &op))?;
    Ok(Ok(Settled { answer: BatchLandAnswer::Landed { integration: to }, settled }))
}

/// Appends the squash to `state`'s batch onto its tip `onto`: Break(ZoneInBatch), with nothing written and nothing
/// settled, when a member already holds the squash's zone; else as join, with the batch's members kept before the
/// new one.
fn append(
    git: &Git,
    common: &Path,
    onto: &Oid,
    state: LandingState,
    squash: &Squash,
    receipts: &Receipts,
) -> Result<Settled<ControlFlow<BatchLandAnswer, Oid>>, LandError> {
    let zone = squash_zone(git, squash)?;
    if let Some(member) = zone_in_batch(&state, &zone) {
        let answer = ControlFlow::Break(BatchLandAnswer::ZoneInBatch { zone, change_id: member.change_id.clone() });
        return Ok(Settled { answer, settled: Vec::new() });
    }
    let earlier = state.members().cloned().collect();
    join(git, common, onto, state.origin_at_start, earlier, squash, receipts)
}

/// Builds the target of landing the squash onto `onto` (landing_target_for, settling `receipts` to `onto`'s side),
/// beside the paths it settled. Conflicted: Break(Conflicted), and no state is written. A commit: the landing state,
/// `origin_at_start` and `earlier` then the squash as the newest member at the target, is written under `common`,
/// and Continue(target) is returned for the op.
fn join(
    git: &Git,
    common: &Path,
    onto: &Oid,
    origin_at_start: Oid,
    earlier: Vec<LandingMember>,
    squash: &Squash,
    receipts: &Receipts,
) -> Result<Settled<ControlFlow<BatchLandAnswer, Oid>>, LandError> {
    let (Settled { answer: target, settled }, zone) = landing_target_for(git, onto, squash, receipts)?;
    let target = match target {
        LandingTarget::Commit(target) => target,
        LandingTarget::Conflicted(files) => {
            return Ok(Settled { answer: ControlFlow::Break(BatchLandAnswer::Conflicted { files }), settled })
        }
    };
    let newest = LandingMember {
        change_id: squash.change_id.clone(),
        zone,
        squash: squash.commit.clone(),
        integration: target.clone(),
    };
    let state = LandingState { origin_at_start, earlier, newest, pending: None };
    write_landing_state(common, &state).map_err(LandError::State)?;
    Ok(Settled { answer: ControlFlow::Continue(target), settled })
}
