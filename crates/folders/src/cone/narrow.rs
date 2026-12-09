//! Sets a folder's cone back after a widen, waiting the default bound for a held folders lock.
//! No unit test: it only calls narrow_waiting, whose header names what covers it.

use std::path::Path;

use gitio::Git;
use oplog::PidProbe;

use super::{narrow_waiting, ConeSet};
use crate::make::{FolderError, FOLDERS_WAIT_DEFAULT};

/// As narrow_waiting, waiting the default FOLDERS_WAIT_DEFAULT (120 s) for a held folders lock.
pub fn narrow(git: &Git, folder: &Path, paths: &[String], pids: &dyn PidProbe) -> Result<ConeSet, FolderError> {
    narrow_waiting(git, folder, paths, pids, FOLDERS_WAIT_DEFAULT)
}
