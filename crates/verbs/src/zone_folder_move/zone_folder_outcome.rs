use std::path::PathBuf;

use super::FolderRefusal;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ZoneFolderOutcome {
    NoFolder,
    AtTip { folder: PathBuf },
    Moved { folder: PathBuf },
    Refused { folder: PathBuf, why: FolderRefusal },
    Failed { folder: PathBuf, why: String },
}
