//! Adds a path a folder needs, waiting the default bound for a held folders lock.
//! No unit test: it only calls need_waiting, whose header names what covers it.

use std::path::Path;

use gitio::Git;
use oplog::PidProbe;

use super::need_waiting;
use crate::make::{FolderError, FOLDERS_WAIT_DEFAULT};
use crate::record::FolderRecord;

/// As need_waiting, waiting the default FOLDERS_WAIT_DEFAULT (120 s) for a held folders lock.
pub fn need(git: &Git, folder: &Path, path: &str, actor: &str, pids: &dyn PidProbe) -> Result<FolderRecord, FolderError> {
    need_waiting(git, folder, path, actor, pids, FOLDERS_WAIT_DEFAULT)
}
