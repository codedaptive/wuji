use std::path::PathBuf;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct HeldFolder {
    pub path: PathBuf,
    pub why: String,
}
