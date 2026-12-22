use std::path::{Path, PathBuf};

use gitio::Git;

use super::remove_folder::remove_folder;
use super::{Removed, SavedState};
use crate::make::FolderError;
use crate::teardown::SetAside;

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
) -> Result<(Removed, Vec<SetAside>), FolderError> {
    remove_folder(git, folder, SavedState { saved, refused, cap }, receipts, origin, actor)
}
