use std::path::PathBuf;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct UnreachableFolder {
    pub path: PathBuf,
    pub why: String,
}
