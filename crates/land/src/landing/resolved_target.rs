use crate::landing::{
    landing_message, outside_conflicts, resolution_values, LandError, LandingTarget, Resolution, ResolvedLandAnswer,
};
use crate::squash::Squash;
use std::ops::ControlFlow;
use wuji_api::{GitHistory, GitObjects};
use wuji_types::Oid;

pub(crate) fn resolved_target<G: ?Sized + GitObjects + GitHistory>(
    git: &G,
    onto: &Oid,
    squash: &Squash,
    name: &str,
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
    let message = landing_message(&squash.change_id, name);
    let parents = [onto.clone(), squash.commit.clone()];
    let commit = git.commit_tree(&resolved, &parents, &message, None, None).map_err(LandError::Git)?;
    Ok(ControlFlow::Continue((commit, Some(resolution))))
}
