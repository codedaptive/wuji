use crate::after_publish::ZoneResolveError;
use crate::guard::GuardError;
use std::path::Path;
use wuji_api::FileSystem;

pub(crate) fn remove_zone_replay_state(fs: &dyn FileSystem, path: &Path) -> Result<(), ZoneResolveError> {
    fs.remove_file(path)
        .map(|_| ())
        .map_err(|error| ZoneResolveError::Write(GuardError::Io { path: path.to_path_buf(), error }))
}
