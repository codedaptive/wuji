use crate::landing::{integration_op, landing_applied, remove_landing_state, LandingState};
use crate::squash::{request_squash_ref, squash_ref};
use std::path::Path;
use wuji_api::{FileSystem, GitRefs, LogOps};
use wuji_types::{Oid, PublishError};

pub(crate) fn finish_publish<G: ?Sized + GitRefs, L: ?Sized + LogOps>(
    git: &G,
    log: &L,
    fs: &dyn FileSystem,
    common: &Path,
    state: &LandingState,
    actor: &str,
) -> Result<(), PublishError> {
    for member in state.members() {
        let refname = match &member.request {
            Some(request) => request_squash_ref(&member.zone, request),
            None => squash_ref(&member.zone),
        };
        if git.read_ref(&refname).map_err(PublishError::Git)?.as_ref() != Some(&member.squash) {
            continue;
        }
        let zero = Oid::parse(&"0".repeat(member.squash.as_str().len())).map_err(PublishError::Git)?;
        let op = integration_op(
            "publish-squash",
            &refname,
            &member.squash,
            &zero,
            &member.change_id,
            log.new_op_id(),
            actor,
            log.unix_now(),
        );
        landing_applied(log.apply(&op)).map_err(PublishError::Land)?;
    }
    remove_landing_state(fs, common).map_err(PublishError::State)
}
