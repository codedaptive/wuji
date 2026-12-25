use std::path::PathBuf;

use wuji_types::Oid;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PausedZone {
    pub folder: PathBuf,
    pub commit: Oid,
    pub origin: Oid,
    pub files: Vec<PathBuf>,
    pub resolved: Vec<PathBuf>,
    pub files_written: bool,
}
