//! FolderMoveOutcome: what moving a folder from one tree to another gave. A declaration only;
//! folder_move_outcome_from_vcs_tests exercises it.

use std::path::PathBuf;

/// The folder moved, or the move was refused and nothing changed.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum FolderMoveOutcome {
    /// The folder's index and files now hold the new tree; local edits and staged work on paths the move does not
    /// change are kept, and every untracked file that already held the new tree's bytes and mode is kept as it
    /// stands, now tracked.
    Moved,
    /// Nothing changed, the index included: a local edit, a staged change or an untracked, not ignored file that
    /// differs from the new tree's entry stood in the way. These are the paths ccvcslib's move named, from its first
    /// answer or from its second after the untracked files equal to the new tree's were taken in, less every path
    /// whose entry in the index that answer came from is the new tree's (git's two-tree merge keeps that entry and its
    /// file as it stands): from the top of the working copy, sorted, with no repeats, in the order ccvcslib answers
    /// them. So a file taken in, a path staged as added equal to the new tree's, and a tracked path staged at the new
    /// tree's entry, edited on disk or not, are never named. The list is never empty, since the path git stopped at
    /// is never one of them.
    Refused(Vec<PathBuf>),
}
