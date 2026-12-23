use std::path::PathBuf;

use crate::record::FolderRecord;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FolderDisk {
    pub path: PathBuf,
    pub record: FolderRecord,
    pub volume: Option<u64>,
    pub files_bytes: u64,
    pub build_bytes: u64,
    pub newest: Option<u64>,
}
