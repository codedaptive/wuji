use crate::Oid;
use std::path::PathBuf;

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ReplayResult {
    Clean(Oid),
    Conflicted {
        commit: Oid,
        replayed_tip: Oid,
        remaining: Vec<Oid>,
        tree: Oid,
        files: Vec<PathBuf>,
    },
}
