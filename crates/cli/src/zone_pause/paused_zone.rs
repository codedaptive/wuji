//! PausedZone: a zone's pause as the cli reads it from wuji-zone-replay.json.
//! A bare type; decode_zone_pause_tests exercises it.

use std::path::PathBuf;

use gitio::Oid;

/// `folder` is the zone folder whose git dir holds the pause; `commit` the commit whose replay onto `origin`
/// conflicted; `files` the conflicted paths; `files_written` whether resolve has already written them into the folder.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PausedZone {
    pub folder: PathBuf,
    pub commit: Oid,
    pub origin: Oid,
    pub files: Vec<PathBuf>,
    pub files_written: bool,
}
