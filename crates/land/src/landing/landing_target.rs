use std::path::PathBuf;
use wuji_types::Oid;

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) enum LandingTarget {
    Commit(Oid),
    Conflicted { tree: Oid, files: Vec<PathBuf> },
}
