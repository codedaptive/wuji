use crate::landing::read_landing_state;
use crate::request_squash::{SquashRequestAnswer, SquashRequestError};
use crate::squash::{read_prior_squash, request_squash_ref, PriorSquash, SquashError};
use gitio::{Git, Oid};

pub(crate) fn check_request_landing(
    git: &Git,
    zone: &str,
    request: &str,
    origin: &Oid,
) -> Result<Result<Option<PriorSquash>, SquashRequestAnswer>, SquashRequestError> {
    let Some(prior) = read_prior_squash(git, &request_squash_ref(zone, request), origin)? else {
        return Ok(Ok(None));
    };
    let common = git.common_dir().map_err(SquashError::Git)?;
    let state = read_landing_state(&common).map_err(SquashRequestError::State)?;
    match state.as_ref().and_then(|state| state.member(&prior.commit)) {
        Some(member) => Ok(Err(SquashRequestAnswer::Landing {
            commit: prior.commit.clone(),
            change_id: member.change_id.clone(),
        })),
        None => Ok(Ok(Some(prior))),
    }
}
