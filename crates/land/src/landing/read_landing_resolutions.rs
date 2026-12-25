use crate::landing::{landing_resolutions, read_landing_state};
use wuji_api::{FileSystem, GitRepo};
use wuji_types::{LandingStateError, Oid};

pub fn read_landing_resolutions<G: ?Sized + GitRepo>(
    git: &G,
    fs: &dyn FileSystem,
) -> Result<Option<Vec<(String, Oid)>>, LandingStateError> {
    let common =
        git.common_dir().map_err(|error| LandingStateError::Git { path: git.repo().to_path_buf(), source: error })?;
    Ok(read_landing_state(fs, &common)?.map(|state| landing_resolutions(&state)))
}
