use crate::git_error_from_vcs_error::git_error_from_vcs_error;
use crate::label_for_vcs::label_for_vcs;
use crate::ref_moves_from_updates::ref_moves_from_updates;
use crate::update_refs_outcome_from_move::update_refs_outcome_from_move;
use crate::Git;
use ccvcslib::{GitVcs, Vcs};
use wuji_types::{GitError, OperationLabel, RefUpdate, UpdateRefsOutcome};

pub(crate) fn git_update_refs_labelled(
    git: &Git,
    updates: &[RefUpdate],
    label: Option<&OperationLabel>,
) -> Result<UpdateRefsOutcome, GitError> {
    Ok(update_refs_outcome_from_move(GitVcs::default().move_refs(
        &git.repo,
        &ref_moves_from_updates(updates),
        label_for_vcs(label).as_ref(),
    ).map_err(git_error_from_vcs_error)?))
}
