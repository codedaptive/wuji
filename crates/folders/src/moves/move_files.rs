//! The file and index step shared by folder moves and restarts.

use std::path::Path;

use gitio::{FolderMoveOutcome, Git, Oid};

use super::move_attempts::move_attempts;
use super::moved_or_refused::moved_or_refused;
use crate::make::FolderError;

/// Runs each try of move_attempts until one moves; the last outcome is the answer. move_attempts always gives at
/// least one try, so the starting Moved is always replaced.
pub(super) fn move_files(
    git: &Git,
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
