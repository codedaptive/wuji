use std::path::PathBuf;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RefusedFile {
    pub path: PathBuf,
    pub size: u64,
    pub cap: u64,
}
