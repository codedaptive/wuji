//! Git::folder_move: Git::folder_move_with_receipts for a caller with no receipts, so no untracked file is deleted.
//! Its tests are folder_move_with_receipts's (named in git_folder_move_with_receipts.rs).

use crate::{FolderMoveOutcome, Git, GitError, Oid};
use std::path::Path;

impl Git {
    /// Moves the index and files of `folder`'s working copy from tree `old` to tree `new`, never HEAD, as
    /// Git::folder_move_with_receipts does with a receipts predicate that matches nothing: every untracked file that
    /// differs from `new`'s entry on a path the move changes stays in the way.
    pub fn folder_move(&self, folder: &Path, old: &Oid, new: &Oid) -> Result<FolderMoveOutcome, GitError> {
        self.folder_move_with_receipts(folder, old, new, &|_| false)
    }
}
