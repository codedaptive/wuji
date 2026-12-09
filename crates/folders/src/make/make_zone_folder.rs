//! Makes a zone's standing folder, waiting the default time for a held folders lock.
//! No unit test: a one-line delegate to make_zone_folder_waiting, whose header names its coverage.

use gitio::Oid;

use super::{make_zone_folder_waiting, FolderError, FolderSetup, FOLDERS_WAIT_DEFAULT};
use crate::record::FolderRecord;

/// As make_zone_folder_waiting, waiting the default FOLDERS_WAIT_DEFAULT (120 s) for a held folders lock.
///
/// The caller runs oplog::recover first, as apply requires.
pub fn make_zone_folder(
    setup: &FolderSetup,
    zone: &str,
    paths: &[String],
    start: Option<&Oid>,
) -> Result<FolderRecord, FolderError> {
    make_zone_folder_waiting(setup, zone, paths, start, FOLDERS_WAIT_DEFAULT)
}
