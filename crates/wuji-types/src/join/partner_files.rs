use std::path::PathBuf;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PartnerFiles {
    pub zone: String,
    pub request: Option<String>,
    pub files: Vec<PathBuf>,
}
