use std::path::PathBuf;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct LeftPartner {
    pub zone: String,
    pub files: Vec<PathBuf>,
}
