use std::path::PathBuf;

use super::SkipKind;
use crate::record::FolderRecord;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SkippedFolder {
    pub path: PathBuf,
    pub record: FolderRecord,
    pub kind: SkipKind,
}
