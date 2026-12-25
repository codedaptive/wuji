use wuji_types::SnapshotTarget;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FolderSavedStateCall {
    pub target: SnapshotTarget,
    pub extra_folders: Vec<String>,
    pub size_cap: u64,
}
