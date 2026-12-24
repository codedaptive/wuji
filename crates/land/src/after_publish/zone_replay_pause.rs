use std::path::PathBuf;
use wuji_types::{MappedCommit, Oid, RefMove};

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ZoneReplayPause {
    pub zone: String,
    pub tip: Oid,
    pub origin: Oid,
    pub commit: Oid,
    pub replayed_tip: Oid,
    pub tree: Oid,
    pub files: Vec<PathBuf>,
    pub resolved: Vec<PathBuf>,
    pub remaining: Vec<Oid>,
    pub mapped: Vec<MappedCommit>,
    pub deletes: Vec<RefMove>,
    pub writes: Vec<RefMove>,
}
