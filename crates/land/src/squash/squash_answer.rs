use crate::squash::Squash;
use std::path::PathBuf;
use wuji_types::Oid;

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum SquashAnswer {
    Made(Squash),
    Same(Squash),
    Nothing { source: Oid },
    Conflicted { files: Vec<PathBuf> },
}
