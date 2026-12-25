use crate::git_error_from_vcs_error::git_error_from_vcs_error;
use crate::folder_move_outcome_from_vcs::folder_move_outcome_from_vcs;
use crate::folder_move_past_identical_untracked::folder_move_past_identical_untracked;
use crate::in_folder::in_folder;
use crate::peeled_tree::peeled_tree;
use crate::Git;
use ccvcslib::{GitVcs, MoveOutcome, Revision, Vcs};
use std::path::Path;
use wuji_types::{FolderMoveOutcome, GitError, Oid};

pub(crate) fn git_folder_move_with_receipts(
    git: &Git,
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
            folder_move_past_identical_untracked(git, folder, &old, &new, paths, receipts)
        }
        moved => Ok(folder_move_outcome_from_vcs(moved)),
    }
}
