use crate::git_error_from_vcs_error::git_error_from_vcs_error;
use crate::label_for_vcs::label_for_vcs;
use crate::push_outcome_from_vcs::push_outcome_from_vcs;
use crate::ref_pushes_from_push_refs::ref_pushes_from_push_refs;
use crate::Git;
use ccvcslib::{GitVcs, Vcs};
use wuji_types::{GitError, OperationLabel, PushOutcome, PushRef};

pub(crate) fn git_push_labelled(
    git: &Git,
    remote: &str,
    refs: &[PushRef],
    label: Option<&OperationLabel>,
    atomic: bool,
) -> Result<Vec<PushOutcome>, GitError> {
    let vcs = GitVcs::default();
    let pushes = ref_pushes_from_push_refs(refs);
    let label = label_for_vcs(label);
    let outcomes = if atomic {
        vcs.push_refs_atomic(&git.repo, remote, &pushes, label.as_ref()).map_err(git_error_from_vcs_error)?
    } else {
        vcs.push_refs(&git.repo, remote, &pushes, label.as_ref()).map_err(git_error_from_vcs_error)?
    };
    Ok(outcomes.into_iter().map(push_outcome_from_vcs).collect())
}
