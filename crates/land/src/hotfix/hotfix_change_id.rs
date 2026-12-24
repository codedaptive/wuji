use crate::landing::PublishError;
use crate::squash::{read_wuji_trailers, SquashError};
use wuji_api::{GitObjects, LogOps};
use wuji_types::ChangeId;

pub(crate) fn hotfix_change_id<G: ?Sized + GitObjects, L: ?Sized + LogOps>(
    git: &G,
    log: &L,
    message: &str,
) -> Result<ChangeId, PublishError> {
    let trailers = read_wuji_trailers(git, message).map_err(|e| PublishError::Squash(SquashError::Trailers(e)))?;
    match trailers.change_id {
        Some(change_id) => Ok(change_id),
        None => log.new_change_id().map_err(|e| PublishError::Squash(SquashError::ChangeId(e))),
    }
}
