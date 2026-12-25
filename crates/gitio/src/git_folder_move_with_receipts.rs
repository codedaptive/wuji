//! Git::folder_move_with_receipts: move the index and files of a folder's working copy from one tree to another (a
//! two-tree merge), never its HEAD, overwriting the untracked receipts in the way. The folder may be the top of the
//! working copy or a subfolder of it. It peels each id to its tree (ccvcslib's question 59, `tree_with_paths`, with no
//! paths, read by peeled_tree) and asks ccvcslib's question 62 (`move_working_copy`) in the folder; a refusal goes to
//! folder_move_past_identical_untracked, which takes in every untracked file that already holds the new tree's entry,
//! deletes every untracked receipt in the way, and asks question 62 again.
//! It asks git, so it has no unit tests. join's tests/resolution/folder_trees.rs covers a move between two trees
//! answering Moved and keeping a local edit the move does not touch; folders' tests/folders/moves.rs covers its
//! refusals over an unstaged, a staged and an untracked file in the way; gitio's tests/typed/tree_ish_writes.rs covers
//! a move given commits, annotated tags, commits whose text is not UTF-8, and trees;
//! tests/typed/folder_move_identical_untracked.rs covers untracked files equal to the new tree's, and those that
//! differ in bytes or mode; tests/typed/folder_move_receipts.rs covers receipts in the way.

use crate::git_error_from_vcs_error::git_error_from_vcs_error;
use crate::folder_move_outcome_from_vcs::folder_move_outcome_from_vcs;
use crate::folder_move_past_identical_untracked::folder_move_past_identical_untracked;
use crate::in_folder::in_folder;
use crate::peeled_tree::peeled_tree;
use crate::Git;
use ccvcslib::{GitVcs, MoveOutcome, Revision, Vcs};
use std::path::Path;
use wuji_types::{FolderMoveOutcome, GitError, Oid};

impl Git {
    /// Moves the index and files of `folder`'s working copy (`folder` is its top or a subfolder of it) from tree `old`
    /// to tree `new`, keeping local edits to paths the move does not change. Each id may be any tree-ish git's
    /// read-tree takes (a commit, an annotated tag, a tree), and its tree is used; an id that names none is git's
    /// read-tree failure, before anything is written. An untracked, not ignored file (absent from `old`'s tree and
    /// from the index) that holds `new`'s bytes and mode at its path is not in the way, and every such file is taken
    /// in at once: it is kept as it stands and ends tracked at `new`. An untracked, not ignored file or link that
    /// differs from `new`'s file, executable file or link at its path, and whose path (from the top of the working
    /// copy) `receipts` matches, is a receipt: when the move is refused, every such receipt is deleted and the move
    /// asked again, which writes `new`'s version where the folder's sparse paths hold the path. A folder at such a
    /// path is never deleted and stays in the way. A path whose index entry already equals `new`'s (staged as added,
    /// or tracked and staged at `new`'s entry, edited on disk or not) is kept by git's two-tree merge with its file as
    /// it stands, so it never stops a move. On a path the move changes, one staged with other content than `new`'s, a
    /// tracked path whose index entry is `old`'s with a local edit, and an untracked, not ignored file that differs
    /// from `new`'s entry and is not a receipt (in a sparse folder, inside its cone or outside it) are in the way:
    /// Refused, naming the paths in the way (from the top of the working copy) with the index as it was, staged work
    /// included, and nothing changed but the receipts deleted. Every Refused is ccvcslib's answer less each named path
    /// whose entry in the index the refusal came from is `new`'s; the list is never empty. On Moved, staged work on
    /// paths the move does not touch is kept. HEAD is never moved. A folder that is not there is refused before git
    /// runs, and a failed git names the folder it ran in (in_folder).
    pub fn folder_move_with_receipts(
        &self,
        folder: &Path,
        old: &Oid,
        new: &Oid,
        receipts: &dyn Fn(&Path) -> bool,
    ) -> Result<FolderMoveOutcome, GitError> {
        let (old, new, first) = in_folder(folder, || -> Result<_, GitError> {
            let vcs = GitVcs::default();
            let tree = |id: &Oid| {
                let id = Revision(id.as_str().to_string());
                peeled_tree(vcs.tree_with_paths(folder, &id, &id, &[]))
            };
            let (old, new) = (tree(old)?, tree(new)?);
            let first = vcs.move_working_copy(folder, &old, &new).map_err(git_error_from_vcs_error)?;
            Ok((old, new, first))
        })?;
        match first {
            MoveOutcome::Refused { paths } => {
                folder_move_past_identical_untracked(self, folder, &old, &new, paths, receipts)
            }
            moved => Ok(folder_move_outcome_from_vcs(moved)),
        }
    }
}
