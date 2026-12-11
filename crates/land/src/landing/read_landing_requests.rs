use crate::landing::{landing_requests, read_landing_state, LandingRequest, LandingStateError};
use gitio::Git;

pub fn read_landing_requests(git: &Git) -> Result<Option<Vec<LandingRequest>>, LandingStateError> {
    let common = git.common_dir().map_err(|error| LandingStateError::Git { path: git.repo.clone(), source: error })?;
    Ok(read_landing_state(&common)?.map(|state| landing_requests(&state)))
}
