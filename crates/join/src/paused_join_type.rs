use wuji_types::Oid;
use std::path::PathBuf;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PausedJoin {
    pub commit: Oid,
    pub request_tip: Oid,
    pub files: Vec<PathBuf>,
}
