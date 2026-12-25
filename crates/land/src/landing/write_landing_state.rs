use crate::landing::{encode_landing_state, landing_state_path, LandingState};
use std::path::Path;
use wuji_api::FileSystem;
use wuji_types::LandingStateError;

pub(crate) fn write_landing_state(
    fs: &dyn FileSystem,
    common: &Path,
    state: &LandingState,
) -> Result<(), LandingStateError> {
    let path = landing_state_path(common);
    fs.write_whole(&path, encode_landing_state(state).as_bytes())
        .map_err(|source| LandingStateError::Write { path, source })
}
