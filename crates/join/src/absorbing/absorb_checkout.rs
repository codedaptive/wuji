use super::absorb_held;
use wuji_api::{GitHistory, GitObjects, GitRefs, GitRepo, LogOps};
use wuji_types::{AbsorbAnswer, JoinRunError, Oid};

#[allow(clippy::too_many_arguments)]
pub fn absorb_checkout<G: ?Sized + GitRepo + GitRefs + GitObjects + GitHistory, L: ?Sized + LogOps>(
    git: &G,
    log: &L,
    parent_ref: &str,
    branch_ref: &str,
    base: &Oid,
    tree: &Oid,
    paths: &[String],
    actor: &str,
) -> Result<AbsorbAnswer, JoinRunError> {
    let parent_tip = git
        .read_ref(parent_ref)
        .map_err(JoinRunError::Git)?
        .ok_or_else(|| JoinRunError::ZoneMissing(parent_ref.to_string()))?;
    let branch_tip = git
        .read_ref(branch_ref)
        .map_err(JoinRunError::Git)?
        .ok_or_else(|| JoinRunError::RequestMissing(branch_ref.to_string()))?;
    let parent = parent_ref.strip_prefix("refs/heads/").unwrap_or(parent_ref);
    let held_why = format!("the commit that last touched these lines is already in {parent}");
    absorb_held(git, log, branch_ref, &branch_tip, &parent_tip, &held_why, base, tree, paths, actor)
}
