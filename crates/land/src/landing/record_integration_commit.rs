use crate::landing::{
    integration_op, landing_applied, write_landing_state, CommitFilesError, CommitFilesStart, LandError,
    LandingMember, LandingState,
};
use wuji_api::{FileSystem, LogOps};
use wuji_types::Oid;

pub(crate) fn record_integration_commit<L: ?Sized + LogOps>(
    log: &L,
    fs: &dyn FileSystem,
    start: CommitFilesStart,
    commit: &Oid,
    actor: &str,
) -> Result<(), CommitFilesError> {
    let CommitFilesStart { integration_ref, tip, common, resolved } = start;
    write_landing_state(fs, &common, &LandingState { pending: Some(commit.clone()), ..resolved.clone() })
        .map_err(LandError::State)
        .map_err(CommitFilesError::Land)?;
    let op = integration_op(
        "land-commit-files",
        &integration_ref,
        &tip,
        commit,
        &resolved.newest.change_id,
        log.new_op_id(),
        actor,
        log.unix_now(),
    );
    landing_applied(log.apply(&op)).map_err(CommitFilesError::Land)?;
    let newest = LandingMember { integration: commit.clone(), ..resolved.newest };
    write_landing_state(fs, &common, &LandingState { newest, pending: None, ..resolved })
        .map_err(LandError::State)
        .map_err(CommitFilesError::Land)
}
