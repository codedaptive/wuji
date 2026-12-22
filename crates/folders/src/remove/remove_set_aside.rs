use std::path::{Path, PathBuf};
use std::time::Duration;

use gitio::Git;
use oplog::PidProbe;

use super::remove_folder::remove_folder;
use super::{Removed, SavedState};
use crate::make::FolderError;
use crate::teardown::{FolderLocks, SetAside};

#[allow(clippy::too_many_arguments)]
pub fn remove_set_aside(
    git: &Git,
    folder: &Path,
    saved: bool,
    refused: &[PathBuf],
    cap: Option<u64>,
    receipts: &dyn Fn(&Path) -> bool,
    origin: &str,
    actor: &str,
    pids: &dyn PidProbe,
    folders_wait: Duration,
) -> Result<(Removed, Vec<SetAside>), FolderError> {
    remove_folder(
        git, folder, SavedState { saved, refused, cap }, receipts, origin, actor,
        FolderLocks { pids, folders_wait },
    )
}
