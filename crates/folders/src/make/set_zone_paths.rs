//! Gives a zone's standing folder a new list of paths, waiting the default time for a held folders lock.
//! No unit test: a one-line delegate to set_zone_paths_waiting, whose header names its coverage.

use std::path::Path;

use gitio::Git;
use oplog::PidProbe;

use super::{set_zone_paths_waiting, FolderError, FOLDERS_WAIT_DEFAULT};
use crate::record::FolderRecord;

/// As set_zone_paths_waiting, waiting the default FOLDERS_WAIT_DEFAULT (120 s) for a held folders lock.
///
/// The caller runs oplog::recover first, as apply requires.
pub fn set_zone_paths(
    git: &Git,
    folder: &Path,
    paths: &[String],
    pids: &dyn PidProbe,
) -> Result<FolderRecord, FolderError> {
    set_zone_paths_waiting(git, folder, paths, pids, FOLDERS_WAIT_DEFAULT)
}
