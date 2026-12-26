use std::path::{Path, PathBuf};

use wuji_api::{FileSystem, GitFolder, GitHistory, GitObjects, GitRefs, GitRepo, LogOps};

use super::remove_folder::remove_folder;
use super::SavedState;
use wuji_types::{FolderError, LockWait, Removed, SetAside};
use crate::teardown::FolderLocks;

#[allow(clippy::too_many_arguments)]
pub fn remove_set_aside<G: GitRepo + GitRefs + GitHistory + GitFolder + GitObjects + ?Sized, L: LogOps>(
    git: &G,
    log: &L,
    fs: &dyn FileSystem,
    folder: &Path,
    saved: bool,
    refused: &[PathBuf],
    cap: Option<u64>,
    receipts: &dyn Fn(&Path) -> bool,
    origin: Option<&str>,
    actor: &str,
    wait: LockWait<'_>,
) -> Result<(Removed, Vec<SetAside>), FolderError> {
    remove_folder(
        git, log, fs, folder, SavedState { saved, refused, cap }, receipts, origin, actor,
        FolderLocks { wait },
    )
}
