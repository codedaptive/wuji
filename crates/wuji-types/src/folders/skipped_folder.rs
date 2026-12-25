use std::path::PathBuf;

use super::{FolderRecord, SkipKind};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SkippedFolder {
    pub path: PathBuf,
    pub record: FolderRecord,
    pub kind: SkipKind,
}
