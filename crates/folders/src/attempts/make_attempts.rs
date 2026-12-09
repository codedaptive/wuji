//! Makes a request's attempt folders, waiting the default bound for a held folders lock.
//! No unit test: it only calls make_attempts_waiting, whose header names what covers it.

use super::make_attempts_waiting;
use crate::make::{FolderError, FolderSetup, FOLDERS_WAIT_DEFAULT};
use crate::record::FolderRecord;

/// As make_attempts_waiting, waiting the default FOLDERS_WAIT_DEFAULT (120 s) for a held folders lock.
pub fn make_attempts(
    setup: &FolderSetup,
    zone: &str,
    request: &str,
    paths: &[String],
    n: u32,
) -> Result<Vec<FolderRecord>, FolderError> {
    make_attempts_waiting(setup, zone, request, paths, n, FOLDERS_WAIT_DEFAULT)
}
