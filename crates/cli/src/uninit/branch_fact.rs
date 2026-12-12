use std::path::PathBuf;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BranchFact {
    pub name: String,
    pub kept: bool,
    pub held: bool,
    pub folder: Option<PathBuf>,
}
