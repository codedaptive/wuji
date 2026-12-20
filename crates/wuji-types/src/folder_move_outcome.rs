use std::path::PathBuf;

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum FolderMoveOutcome {
    Moved,
    Refused(Vec<PathBuf>),
}
