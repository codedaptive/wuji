use std::path::PathBuf;

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct ParentFollower {
    pub path: PathBuf,
}
