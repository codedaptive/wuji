use crate::landing::{batch_members, read_landing_state, BatchMember, LandingStateError};
use wuji_api::{FileSystem, GitRepo};

pub fn read_landing_batch<G: ?Sized + GitRepo>(
    git: &G,
    fs: &dyn FileSystem,
) -> Result<Option<Vec<BatchMember>>, LandingStateError> {
    let common =
        git.common_dir().map_err(|error| LandingStateError::Git { path: git.repo().to_path_buf(), source: error })?;
    Ok(read_landing_state(fs, &common)?.map(|state| batch_members(&state)))
}
