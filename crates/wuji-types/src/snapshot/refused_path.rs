use std::path::PathBuf;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RefusedPath {
    pub path: PathBuf,
    pub why: String,
}
