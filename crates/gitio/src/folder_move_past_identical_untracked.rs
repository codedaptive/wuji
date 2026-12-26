use crate::git_index_tree::git_index_tree;
use crate::git_tree_with_paths_answered::git_tree_with_paths_answered;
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

pub(crate) fn folder_move_past_identical_untracked(
    git: &Git,
    folder: &Path,
    old: &Revision,
    new: &Revision,
    refused: Vec<String>,
    receipts: &dyn Fn(&Path) -> bool,
) -> Result<FolderMoveOutcome, GitError> {
    let index = git_index_tree(folder).map_err(|error| match error {
        IndexTreeError::Unmerged { .. } => GitError::refusal(Vec::new(), error.to_string()),
        IndexTreeError::Git(error) => error,
    })?;
    let (old_oid, new_oid) = (oid_from_revision(old.clone())?, oid_from_revision(new.clone())?);
    let first_refusal = || -> Result<FolderMoveOutcome, GitError> {
        Ok(FolderMoveOutcome::Refused(still_in_the_way(git, &index, &new_oid, &refused)?))
    };
    let vcs = GitVcs::default();
    let top = vcs.working_copy_root(folder).map_err(|error| git_error_in_folder(folder, error, Path::is_dir))?;
    let files = oid_from_revision(
        vcs.files_as_tree(&top, old, &[]).map_err(|error| git_error_in_folder(&top, error, Path::is_dir))?,
    )?;
    let candidates = identical_untracked_candidates(git, &old_oid, &index, &files, &new_oid)?;
    let receipt_paths = receipt_candidates(git, &old_oid, &index, &files, &new_oid, receipts)?;
    if candidates.is_empty() && receipt_paths.is_empty() {
        return first_refusal();
    }
    let Some(taken_in) = taken_in(git, &index, &files, &candidates, !receipt_paths.is_empty())? else {
        return first_refusal();
    };
    delete_receipts(&top, &receipt_paths)?;
    let in_folder = |error: VcsError| git_error_in_folder(folder, error, Path::is_dir);
    vcs.set_index(folder, &Revision(taken_in.as_str().to_string())).map_err(in_folder)?;
    let restore = || vcs.set_index(folder, &Revision(index.as_str().to_string())).map_err(in_folder);
    let paths = match vcs.move_working_copy(folder, old, new) {
        Ok(MoveOutcome::Moved) => return Ok(FolderMoveOutcome::Moved),
        Ok(MoveOutcome::Refused { paths }) => paths,
        Err(error) => {
            let _ = restore();
            return Err(in_folder(error));
        }
    };
    restore()?;
    Ok(FolderMoveOutcome::Refused(still_in_the_way(git, &taken_in, &new_oid, &paths)?))
}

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
    match git_tree_with_paths_answered(git, index, files, candidates) {
        Ok(taken_in) => Ok(Some(taken_in)),
        Err(TreeWithPathsAnswerError::Refused(_)) => Ok(receipts.then(|| index.clone())),
        Err(error) => Err(GitError::from(error)),
    }
}

fn still_in_the_way(git: &Git, index: &Oid, new: &Oid, paths: &[String]) -> Result<Vec<PathBuf>, GitError> {
    let mut kept = Vec::new();
    for path in paths.iter().map(PathBuf::from) {
        if !same_tree_entry(git, index, new, &path)? {
            kept.push(path);
        }
    }
    Ok(kept)
}
