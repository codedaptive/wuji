use std::path::Path;

use wuji_api::GitFolder;
use wuji_types::{FolderMoveOutcome, Oid};

use super::move_attempts::move_attempts;
use super::moved_or_refused::moved_or_refused;
use crate::make::FolderError;

pub(super) fn move_files<G: GitFolder + ?Sized>(
    git: &G,
    folder: &Path,
    old: &Oid,
    new: &Oid,
    index_tree: Option<&Oid>,
    receipts: &dyn Fn(&Path) -> bool,
) -> Result<(), FolderError> {
    let mut outcome = FolderMoveOutcome::Moved;
    for attempt in move_attempts(old, index_tree) {
        if let Some(tree) = attempt.set_index {
            git.set_index(folder, tree).map_err(FolderError::Git)?;
        }
        outcome = git.folder_move_with_receipts(folder, attempt.from, new, receipts).map_err(FolderError::Git)?;
        if outcome == FolderMoveOutcome::Moved {
            break;
        }
    }
    moved_or_refused(folder, outcome)
}
