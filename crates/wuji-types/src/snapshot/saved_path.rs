use crate::SavedChange;
use std::path::PathBuf;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SavedPath {
    pub path: PathBuf,
    pub change: SavedChange,
}
