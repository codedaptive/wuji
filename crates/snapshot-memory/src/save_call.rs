use wuji_types::{SaveRule, SnapshotTarget};

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SaveCall {
    pub target: SnapshotTarget,
    pub sentence: String,
    pub extra_folders: Vec<String>,
    pub size_cap: u64,
    pub rule: SaveRule,
}
