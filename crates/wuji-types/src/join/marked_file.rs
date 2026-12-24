use std::path::PathBuf;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct MarkedFile {
    pub path: PathBuf,
    pub lines: Vec<usize>,
}
