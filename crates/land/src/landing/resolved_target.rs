//! resolved_target: the commit a landing on a resolution lands at, from the landing's target (SPEC-land 03, "A
//! landing on a resolution").
//! No unit test: it runs git; outside_conflicts_tests covers the paths it refuses. Covered by the landing_zit tests in
//! resolution.rs: resolved_landing_records_tree_state_op_and_attribution, fast_forward_is_not_conflicted,
//! clean_merge_is_not_conflicted, resolution_changing_a_path_outside_conflicts_is_refused and
//! non_blob_resolution_at_conflicted_path_is_refused_without_state.

use crate::landing::{
    landing_message, outside_conflicts, resolution_values, LandError, LandingTarget, Resolution, ResolvedLandAnswer,
};
use crate::squash::Squash;
use gitio::{Git, Oid};
use std::ops::ControlFlow;

/// A commit target (a fast-forward or a clean merge) takes no resolution: Break(NotConflicted). Conflicted on
/// `files`, with the settled merge tree `tree`: the resolution's tree R (gitio tree_of) may differ from `tree` only
/// at paths of `files` (gitio changed_files); any other is Break(OutsideConflicts) naming each. R's entries at
/// `files` are then read as the land op will read them (resolution_values): a gitlink there, or an empty folder,
/// is LandError::Git (NotABlob); a folder holding files puts those files outside `files`, so it is OutsideConflicts
/// above, naming its nested paths. Else the landing merge commit is written with tree R, parents [`onto`, the squash]
/// and the landing message naming the change ID and `zone`: Continue with it and the resolution, its paths
/// `files`. Nothing but git objects is written here.
pub(crate) fn resolved_target(
    git: &Git,
    onto: &Oid,
    squash: &Squash,
    zone: &str,
    resolution: &Oid,
    target: LandingTarget,
) -> Result<ControlFlow<ResolvedLandAnswer, (Oid, Option<Resolution>)>, LandError> {
    let LandingTarget::Conflicted { tree, files } = target else {
        return Ok(ControlFlow::Break(ResolvedLandAnswer::NotConflicted));
    };
    let resolved = git.tree_of(resolution).map_err(LandError::Git)?;
    let outside = outside_conflicts(&git.changed_files(&tree, &resolved).map_err(LandError::Git)?, &files);
    if !outside.is_empty() {
        return Ok(ControlFlow::Break(ResolvedLandAnswer::OutsideConflicts { paths: outside }));
    }
    let resolution = Resolution { commit: resolution.clone(), paths: files };
    resolution_values(git, &resolution)?;
    let message = landing_message(&squash.change_id, zone);
    let parents = [onto.clone(), squash.commit.clone()];
    let commit = git.commit_tree(&resolved, &parents, &message, None, None).map_err(LandError::Git)?;
    Ok(ControlFlow::Continue((commit, Some(resolution))))
}
