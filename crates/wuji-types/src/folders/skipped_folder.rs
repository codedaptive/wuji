use std::path::PathBuf;

use super::{ListedRecord, SkipKind};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SkippedFolder {
    pub path: PathBuf,
    pub record: ListedRecord,
    pub kind: SkipKind,
}
