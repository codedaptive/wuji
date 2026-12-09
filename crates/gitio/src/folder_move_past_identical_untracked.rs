//! folder_move_past_identical_untracked: Git::folder_move's answer when ccvcslib's question 62 (`move_working_copy`)
//! refuses. An untracked, not ignored file (absent from `old`'s tree and from the index) holding `new`'s bytes and mode
//! is not in the way, and every such file is taken in at once: the candidates are found from the files,
//! not from q62's answer. It reads the index as a tree (question 58, `index_as_tree`, through Git::index_tree) and
//! the files of the folder's working copy, from its top (question 8, `working_copy_root`), as a tree (question 57,
//! `files_as_tree`), finds the candidates with
//! identical_untracked_candidates (questions 2 and 46), lays them on the index (question 59, `tree_with_paths`,
//! through Git::tree_with_paths_answered; question 61, `set_index`) and asks question 62 again from `old`. q62 also
//! names each path the move changes that differs locally, but git's two-tree merge keeps a path whose index entry
//! already equals `new`'s, and its file as it stands, so every refusal it answers is given less each named path
//! whose entry in the index that refusal came from is `new`'s (same_tree_entry, question 46). Its answers: no
//! candidate or a question 59 refusal take nothing in and answer the first refusal less those paths, read against
//! the index's tree; a second refusal sets the index back and answers that refusal less those paths, read against
//! the taken-in tree. All of it asks git, so it has no unit tests; the
//! ZIT tests/typed/folder_move_identical_untracked.rs covers it.

use crate::identical_untracked_candidates::identical_untracked_candidates;
use crate::oid_from_revision::oid_from_revision;
use crate::same_tree_entry::same_tree_entry;
use crate::{FolderMoveOutcome, Git, GitError, IndexTreeError, Oid, TreeWithPathsAnswerError};
use ccvcslib::{GitVcs, MoveOutcome, Revision, Vcs};
use std::path::{Path, PathBuf};

/// `refused` is q62's refusal of moving `folder` from tree `old` to tree `new`. Reads objects only, leaving the index
/// and files untouched, until it has candidates: then it sets the index to the index's tree with the candidates taken
/// from the working copy's files (q8, q57, q59, q61) and asks q62 again from `old` to `new`, never from that index.
/// Every Refused it answers is q62's refusal less each named path whose entry in the index that refusal came from
/// equals `new`'s, in q62's order.
/// - No candidate, or a q59 refusal of the candidates: Refused(`refused` less those paths, read against the index's
///   tree), with nothing changed; a q59 refusal is not expected, as every candidate is a file entry of F. q8's, q57's,
///   q58's and q59's failures are GitErrors.
/// - The second q62 answers Moved: Moved.
/// - The second q62 refuses: the index is set back to the index's tree and that refusal, less those paths read against
///   the taken-in tree, is the answer, with nothing changed. A failure of the second q62 is answered after the same
///   restore.
pub(crate) fn folder_move_past_identical_untracked(
    git: &Git,
    folder: &Path,
    old: &Revision,
    new: &Revision,
    refused: Vec<String>,
) -> Result<FolderMoveOutcome, GitError> {
    let index = git.index_tree(folder).map_err(|error| match error {
        // Not expected: on an unmerged index q62 fails first (git asks to resolve the index), so Git::folder_move
        // answers that failure before calling this.
        IndexTreeError::Unmerged { .. } => GitError::refusal(Vec::new(), error.to_string()),
        IndexTreeError::Git(error) => error,
    })?;
    let (old_oid, new_oid) = (oid_from_revision(old.clone())?, oid_from_revision(new.clone())?);
    let first_refusal = || -> Result<FolderMoveOutcome, GitError> {
        Ok(FolderMoveOutcome::Refused(still_in_the_way(git, &index, &new_oid, &refused)?))
    };
    let vcs = GitVcs::default();
    // q57 takes only a working copy's top; q62's and q58's paths are from that top too, so F is read there.
    let top = vcs.working_copy_root(folder)?;
    let files = oid_from_revision(vcs.files_as_tree(&top, old, &[])?)?;
    let candidates = identical_untracked_candidates(git, &old_oid, &index, &files, &new_oid)?;
    if candidates.is_empty() {
        return first_refusal();
    }
    let taken_in = match git.tree_with_paths_answered(&index, &files, &candidates) {
        Ok(taken_in) => taken_in,
        Err(TreeWithPathsAnswerError::Refused(_)) => return first_refusal(),
        Err(error) => return Err(GitError::from(error)),
    };
    vcs.set_index(folder, &Revision(taken_in.as_str().to_string()))?;
    let restore = || vcs.set_index(folder, &Revision(index.as_str().to_string()));
    let paths = match vcs.move_working_copy(folder, old, new) {
        Ok(MoveOutcome::Moved) => return Ok(FolderMoveOutcome::Moved),
        // q62 also names each path the move changes that differs locally (a taken-in file is one), so a path whose
        // index entry equals `new`'s is dropped from its answer.
        Ok(MoveOutcome::Refused { paths }) => paths,
        // q62's own failure is the answer; a failure of the restore after it is dropped, as only one error is
        // answered and q62's is the cause.
        Err(error) => {
            let _ = restore();
            return Err(GitError::from(error));
        }
    };
    restore()?;
    Ok(FolderMoveOutcome::Refused(still_in_the_way(git, &taken_in, &new_oid, &paths)?))
}

/// The `paths` q62 named, in its order, less each one whose entry in `index` (the index the refusal came from, as a
/// tree) equals `new`'s: the same file, executable file or link kind and the same blob id, whether or not `old` has
/// the path. git's two-tree merge keeps such an entry and leaves its file as it is, edited or not, so it is not in
/// the way. A path staged other than `new`'s, or tracked at `old`'s entry with a local edit, stays.
fn still_in_the_way(git: &Git, index: &Oid, new: &Oid, paths: &[String]) -> Result<Vec<PathBuf>, GitError> {
    let mut kept = Vec::new();
    for path in paths.iter().map(PathBuf::from) {
        if !same_tree_entry(git, index, new, &path)? {
            kept.push(path);
        }
    }
    Ok(kept)
}
