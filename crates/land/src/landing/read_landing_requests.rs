use crate::landing::{landing_requests, read_landing_state};
use wuji_api::{FileSystem, GitRepo};
use wuji_types::{LandingRequest, LandingStateError};

pub fn read_landing_requests<G: ?Sized + GitRepo>(
    git: &G,
    fs: &dyn FileSystem,
) -> Result<Option<Vec<LandingRequest>>, LandingStateError> {
    let common =
        git.common_dir().map_err(|error| LandingStateError::Git { path: git.repo().to_path_buf(), source: error })?;
    Ok(read_landing_state(fs, &common)?.map(|state| landing_requests(&state)))
}
