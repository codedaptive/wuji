//! PausedZone: the cli's view of land's ZoneReplayState for one zone folder, read from its wuji-zone-replay.json.
//! A bare type; zone_status_report_tests, join_paused_refusal_tests and zone_resolve_report_tests exercise it.

use std::path::PathBuf;

use wuji_types::Oid;

/// `folder` is the zone folder whose git dir holds the pause; `commit` the commit whose replay onto `origin`
/// conflicted; `files` the conflicted paths; `resolved` the conflicted paths of the rounds already resolved;
/// `files_written` whether resolve has already written `files` into the folder.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PausedZone {
    pub folder: PathBuf,
    pub commit: Oid,
    pub origin: Oid,
    pub files: Vec<PathBuf>,
    pub resolved: Vec<PathBuf>,
    pub files_written: bool,
}
