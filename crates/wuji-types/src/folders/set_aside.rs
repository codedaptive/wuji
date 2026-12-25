use std::path::PathBuf;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SetAside {
    pub path: PathBuf,
    pub file: PathBuf,
}
