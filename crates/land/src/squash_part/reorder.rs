use std::path::PathBuf;
use wuji_types::{MappedCommit, Oid};

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Reorder {
    pub(crate) new_tip: Oid,
    pub(crate) mapped: Vec<MappedCommit>,
    pub(crate) source: Oid,
    pub(crate) settled: Vec<PathBuf>,
}
