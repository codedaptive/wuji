//! Makes a request's folder, waiting the default time for a held folders lock.
//! No unit test: a one-line delegate to make_request_folder_waiting, whose header names its coverage.

use super::{make_request_folder_waiting, FolderError, FolderSetup, FOLDERS_WAIT_DEFAULT};
use crate::record::FolderRecord;

/// As make_request_folder_waiting, waiting the default FOLDERS_WAIT_DEFAULT (120 s) for a held folders lock.
///
/// The caller runs oplog::recover first, as apply requires.
pub fn make_request_folder(
    setup: &FolderSetup,
    zone: &str,
    request: &str,
    paths: &[String],
) -> Result<FolderRecord, FolderError> {
    make_request_folder_waiting(setup, zone, request, paths, FOLDERS_WAIT_DEFAULT)
}
