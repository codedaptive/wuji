use crate::landing::{integration_op, landing_applied, LandingState, PublishError};
use crate::squash::LandRefs;
use wuji_api::LogOps;
use wuji_types::ProtectedRef;

pub(crate) fn advance_origin<L: ?Sized + LogOps>(
    log: &L,
    refs: &LandRefs,
    state: &LandingState,
    actor: &str,
) -> Result<(), PublishError> {
    let origin_ref = format!("refs/heads/{}", refs.origin_branch);
    let op = integration_op(
        "publish-origin",
        &origin_ref,
        &state.origin_at_start,
        &state.newest.integration,
        &state.newest.change_id,
        log.new_op_id(),
        actor,
        log.unix_now(),
    );
    let protected = [ProtectedRef { refname: origin_ref, by: "publish".to_string() }];
    landing_applied(log.apply_protected(&op, &protected)).map_err(PublishError::Land)
}
