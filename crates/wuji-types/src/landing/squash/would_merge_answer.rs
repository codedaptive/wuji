use std::path::PathBuf;

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum WouldMerge {
    Yes,
    No { files: Vec<PathBuf> },
}
