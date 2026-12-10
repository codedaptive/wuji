//! remove_zone_replay_state: removes a zone folder's wuji-zone-replay.json once its resolve moved the zone.
//! No unit test: it removes a real file. tests/after_publish_zit (resolving.rs) covers it: the state file is gone after
//! every Moved answer, resolve_repeat_after_op_only_removes_saved_state's repeat included.

use crate::after_publish::ZoneResolveError;
use crate::guard::GuardError;
use std::io::ErrorKind;
use std::path::Path;

/// Removes the state at `path`. A file already gone is done, so a repeat after a kill succeeds; any other failure is
/// Write (GuardError::Io naming the path).
pub(crate) fn remove_zone_replay_state(path: &Path) -> Result<(), ZoneResolveError> {
    match std::fs::remove_file(path) {
        Err(error) if error.kind() != ErrorKind::NotFound => {
            Err(ZoneResolveError::Write(GuardError::Io { path: path.to_path_buf(), error }))
        }
        _ => Ok(()),
    }
}
