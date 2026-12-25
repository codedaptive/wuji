use std::path::PathBuf;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SetAsideLeft {
    pub path: PathBuf,
    pub why: String,
}
