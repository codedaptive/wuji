use crate::landing::{read_landing_state, resolve_landing_state, LandingState};
use crate::squash::read_tip;
use std::path::Path;
use wuji_api::{FileSystem, GitRefs};
use wuji_types::{LandRefs, PublishError};

pub(crate) fn read_resolved_landing_state<G: ?Sized + GitRefs>(
    git: &G,
    fs: &dyn FileSystem,
    common: &Path,
    refs: &LandRefs,
) -> Result<Option<LandingState>, PublishError> {
    let Some(state) = read_landing_state(fs, common).map_err(PublishError::State)? else {
        return Ok(None);
    };
    if state.pending.is_none() {
        return Ok(Some(state));
    }
    let integration_ref = format!("refs/heads/{}", refs.integration_branch);
    Ok(Some(resolve_landing_state(state, &read_tip(git, &integration_ref).map_err(PublishError::Squash)?)))
}
