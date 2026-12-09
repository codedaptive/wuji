//! Widens a folder's cone for one run, waiting the default bound for a held folders lock.
//! No unit test: it only calls widen_waiting, whose header names what covers it.

use std::path::Path;

use gitio::Git;
use oplog::PidProbe;

use super::{widen_waiting, ConeSet};
use crate::make::{FolderError, FOLDERS_WAIT_DEFAULT};

/// As widen_waiting, waiting the default FOLDERS_WAIT_DEFAULT (120 s) for a held folders lock.
pub fn widen(git: &Git, folder: &Path, paths: &[String], pids: &dyn PidProbe) -> Result<ConeSet, FolderError> {
    widen_waiting(git, folder, paths, pids, FOLDERS_WAIT_DEFAULT)
}
