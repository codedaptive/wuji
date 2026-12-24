use crate::landing::read_landing_state;
use crate::request_squash::{SquashRequestAnswer, SquashRequestError};
use crate::squash::{read_prior_squash, request_squash_ref, PriorSquash, SquashError};
use wuji_api::{FileSystem, GitHistory, GitObjects, GitRefs, GitRepo};
use wuji_types::Oid;

pub(crate) fn check_request_landing<G: ?Sized + GitRepo + GitRefs + GitObjects + GitHistory>(
    git: &G,
    fs: &dyn FileSystem,
    zone: &str,
    request: &str,
    origin: &Oid,
) -> Result<Result<Option<PriorSquash>, SquashRequestAnswer>, SquashRequestError> {
    let Some(prior) = read_prior_squash(git, &request_squash_ref(zone, request), origin)? else {
        return Ok(Ok(None));
    };
    let common = git.common_dir().map_err(SquashError::Git)?;
    let state = read_landing_state(fs, &common).map_err(SquashRequestError::State)?;
    match state.as_ref().and_then(|state| state.member(&prior.commit)) {
        Some(member) => Ok(Err(SquashRequestAnswer::Landing {
            commit: prior.commit.clone(),
            change_id: member.change_id.clone(),
        })),
        None => Ok(Ok(Some(prior))),
    }
}
