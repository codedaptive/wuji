use crate::landing::landing_state_path;
use std::path::Path;
use wuji_api::FileSystem;
use wuji_types::LandingStateError;

pub(crate) fn remove_landing_state(fs: &dyn FileSystem, common: &Path) -> Result<(), LandingStateError> {
    let path = landing_state_path(common);
    fs.remove_file(&path).map(|_| ()).map_err(|source| LandingStateError::Remove { path, source })
}
