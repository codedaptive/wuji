use std::path::PathBuf;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct OverlapPair {
    pub first: String,
    pub second: String,
    pub paths: Vec<PathBuf>,
}
