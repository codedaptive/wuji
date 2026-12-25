use std::path::PathBuf;

use wuji_types::FolderRecord;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FolderContext {
    pub toplevel: PathBuf,
    pub git_dir: PathBuf,
    pub common: PathBuf,
    pub record: FolderRecord,
}
