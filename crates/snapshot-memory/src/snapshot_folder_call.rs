use wuji_types::SnapshotTarget;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SnapshotFolderCall {
    pub target: SnapshotTarget,
    pub extra_folders: Vec<String>,
    pub size_cap: u64,
}
