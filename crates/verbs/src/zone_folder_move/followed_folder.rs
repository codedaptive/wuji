use std::path::PathBuf;

use super::ZoneFolderOutcome;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum FollowedFolder {
    Brought(ZoneFolderOutcome),
    OnMerge(PathBuf),
}
