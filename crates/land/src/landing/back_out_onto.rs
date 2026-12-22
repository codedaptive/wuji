use crate::landing::{
    decide_back_out, integration_op, landing_applied, read_landing_state, remove_landing_state,
    resolve_landing_state, BackOutStep, BatchBackOutAnswer, LandError,
};
use crate::squash::{read_tip, LandRefs};
use gitio::{Git, Oid};
use oplog::{apply, new_op_id, unix_now};

pub(crate) fn back_out_onto(
    git: &Git,
    refs: &LandRefs,
    actor: &str,
    onto: Option<&Oid>,
) -> Result<BatchBackOutAnswer, LandError> {
    let origin = match onto {
        Some(onto) => onto.clone(),
        None => read_tip(git, &format!("refs/heads/{}", refs.origin_branch)).map_err(LandError::Squash)?,
    };
    let integration_ref = format!("refs/heads/{}", refs.integration_branch);
    let integration = read_tip(git, &integration_ref).map_err(LandError::Squash)?;
    let common = git.common_dir().map_err(LandError::Git)?;
    let state = read_landing_state(&common)
        .map_err(LandError::State)?
        .map(|state| resolve_landing_state(state, &integration));
    let origin_descends = match (onto, state.as_ref()) {
        (None, Some(state)) if origin != state.origin_at_start => {
            git.is_ancestor(&state.origin_at_start, &origin).map_err(LandError::Git)?
        }
        _ => false,
    };
    let (landed, target) = match decide_back_out(&origin, &integration, state.as_ref(), origin_descends) {
        BackOutStep::Nothing => {
            remove_landing_state(&common).map_err(LandError::State)?;
            return Ok(BatchBackOutAnswer::NothingToBackOut);
        }
        BackOutStep::NoState => return Err(LandError::NoLandingState { origin, integration }),
        BackOutStep::Elsewhere { expected } => {
            return Err(LandError::IntegrationElsewhere { expected, actual: integration })
        }
        BackOutStep::Revert { landed, onto } => (landed, onto),
    };
    let op = integration_op(
        "land-back-out",
        &integration_ref,
        &integration,
        onto.unwrap_or(&target),
        &landed.newest.change_id,
        new_op_id(),
        actor,
        unix_now(),
    );
    landing_applied(apply(git, &common, &op))?;
    remove_landing_state(&common).map_err(LandError::State)?;
    let change_ids = landed.members().map(|member| member.change_id.clone()).collect();
    Ok(BatchBackOutAnswer::BackedOut { change_id: landed.newest.change_id, change_ids })
}
