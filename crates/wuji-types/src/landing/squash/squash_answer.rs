use crate::{Oid, Squash};
use std::path::PathBuf;

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum SquashAnswer {
    Made(Squash),
    Same(Squash),
    Nothing { source: Oid },
    Conflicted { files: Vec<PathBuf> },
}
