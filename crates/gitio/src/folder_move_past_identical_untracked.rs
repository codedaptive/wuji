//! folder_move_past_identical_untracked: Git::folder_move_with_receipts's answer when ccvcslib's question 62
//! (`move_working_copy`) refuses. It reads the index as a tree, I (question 58, through Git::index_tree), and the
//! working copy's files from its top (question 8, `working_copy_root`) as a tree, F (question 57, `files_as_tree`);
//! finds from them the untracked files holding `new`'s entry (identical_untracked_candidates) and the untracked
//! receipts in the way (receipt_candidates); deletes the receipts (delete_receipts); sets the index to I with the
//! take-in candidates laid on it from F (question 59 through Git::tree_with_paths_answered; question 61,
//! `set_index`); and asks question 62 again from `old`. Every refusal it answers leaves out each named path whose
//! entry in the index the refusal came from is `new`'s (same_tree_entry, question 46), as git's two-tree merge keeps
//! such a path. All of it asks git, so it has no unit tests; the ZITs tests/typed/folder_move_identical_untracked.rs
//! and tests/typed/folder_move_receipts.rs cover it.

use crate::delete_receipts::delete_receipts;
use crate::git_error_in_folder::git_error_in_folder;
use crate::identical_untracked_candidates::identical_untracked_candidates;
use crate::oid_from_revision::oid_from_revision;
use crate::receipt_candidates::receipt_candidates;
use crate::same_tree_entry::same_tree_entry;
use crate::Git;
use ccvcslib::{GitVcs, MoveOutcome, Revision, Vcs, VcsError};
use std::path::{Path, PathBuf};
use wuji_types::{FolderMoveOutcome, GitError, IndexTreeError, Oid, TreeWithPathsAnswerError};

/// `refused` is q62's refusal of moving `folder` from tree `old` to tree `new`; `receipts` matches receipt paths from
/// the working copy's top. Every Refused it answers is a q62 refusal less each named path whose entry in the index
/// that refusal came from equals `new`'s, in q62's order.
/// - No take-in and no receipt candidate: Refused(`refused` less those paths, read against I), nothing changed. A q59
///   refusal of the take-in candidates answers the same when there is no receipt candidate, and is otherwise dropped
///   with I kept as the index. q8's, q57's, q58's and q59's failures are GitErrors; a failed git run in a folder
///   names it (git_error_in_folder): `folder` for q8, q58, q61 and q62, the working copy's top for q57.
/// - Otherwise it deletes the receipt candidates, sets the index to I with the take-in candidates from F, and asks q62
///   again from `old`, never from that index. Moved: Moved. Refused: the index is set back to I and that refusal,
///   less those paths read against the taken-in tree, is the answer. A failure of the second q62 is answered after
///   the same restore. The deleted receipts stay deleted either way.
pub(crate) fn folder_move_past_identical_untracked(
    git: &Git,
    folder: &Path,
    old: &Revision,
    new: &Revision,
    refused: Vec<String>,
    receipts: &dyn Fn(&Path) -> bool,
) -> Result<FolderMoveOutcome, GitError> {
    let index = git.index_tree(folder).map_err(|error| match error {
        // Not expected: on an unmerged index q62 fails first (git asks to resolve the index), so
        // Git::folder_move_with_receipts answers that failure before calling this.
        IndexTreeError::Unmerged { .. } => GitError::refusal(Vec::new(), error.to_string()),
        IndexTreeError::Git(error) => error,
    })?;
    let (old_oid, new_oid) = (oid_from_revision(old.clone())?, oid_from_revision(new.clone())?);
    let first_refusal = || -> Result<FolderMoveOutcome, GitError> {
        Ok(FolderMoveOutcome::Refused(still_in_the_way(git, &index, &new_oid, &refused)?))
    };
    let vcs = GitVcs::default();
    // q57 takes only a working copy's top; q62's and q58's paths are from that top too, so F is read there.
    let top = vcs.working_copy_root(folder).map_err(|error| git_error_in_folder(folder, error))?;
    let files = oid_from_revision(vcs.files_as_tree(&top, old, &[]).map_err(|error| git_error_in_folder(&top, error))?)?;
    let candidates = identical_untracked_candidates(git, &old_oid, &index, &files, &new_oid)?;
    let receipt_paths = receipt_candidates(git, &old_oid, &index, &files, &new_oid, receipts)?;
    if candidates.is_empty() && receipt_paths.is_empty() {
        return first_refusal();
    }
    let Some(taken_in) = taken_in(git, &index, &files, &candidates, !receipt_paths.is_empty())? else {
        return first_refusal();
    };
    delete_receipts(&top, &receipt_paths)?;
    let in_folder = |error: VcsError| git_error_in_folder(folder, error);
    vcs.set_index(folder, &Revision(taken_in.as_str().to_string())).map_err(in_folder)?;
    let restore = || vcs.set_index(folder, &Revision(index.as_str().to_string())).map_err(in_folder);
    let paths = match vcs.move_working_copy(folder, old, new) {
        Ok(MoveOutcome::Moved) => return Ok(FolderMoveOutcome::Moved),
        // q62 also names each path the move changes that differs locally (a taken-in file is one), so a path whose
        // index entry equals `new`'s is dropped from its answer.
        Ok(MoveOutcome::Refused { paths }) => paths,
        // q62's own failure is the answer; a failure of the restore after it is dropped, as only one error is
        // answered and q62's is the cause.
        Err(error) => {
            let _ = restore();
            return Err(in_folder(error));
        }
    };
    restore()?;
    Ok(FolderMoveOutcome::Refused(still_in_the_way(git, &taken_in, &new_oid, &paths)?))
}

/// The index to move from: `index` with the take-in `candidates` laid on it from `files`, or `index` itself when there
/// is no candidate. None when q59 refuses the candidates and there are no receipts to delete, so nothing is changed;
/// with receipts to delete, a q59 refusal leaves `index` as it is and the move is still asked.
fn taken_in(
    git: &Git,
    index: &Oid,
    files: &Oid,
    candidates: &[PathBuf],
    receipts: bool,
) -> Result<Option<Oid>, GitError> {
    if candidates.is_empty() {
        return Ok(Some(index.clone()));
    }
    match git.tree_with_paths_answered(index, files, candidates) {
        Ok(taken_in) => Ok(Some(taken_in)),
        // Not expected, as every candidate is a file entry of F.
        Err(TreeWithPathsAnswerError::Refused(_)) => Ok(receipts.then(|| index.clone())),
        Err(error) => Err(GitError::from(error)),
    }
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
