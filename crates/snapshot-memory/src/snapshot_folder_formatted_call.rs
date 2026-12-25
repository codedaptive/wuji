use wuji_types::{Formatter, SnapshotTarget};

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SnapshotFolderFormattedCall {
    pub target: SnapshotTarget,
    pub extra_folders: Vec<String>,
    pub size_cap: u64,
    pub formatter: Option<Formatter>,
}
