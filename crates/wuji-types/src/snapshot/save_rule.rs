use std::path::PathBuf;

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct SaveRule {
    pub allowed: Vec<PathBuf>,
    pub named: Vec<PathBuf>,
    pub refuse: Vec<String>,
}
