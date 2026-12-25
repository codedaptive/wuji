use crate::landing::{resolve_landing_state, LandingState};
use wuji_types::{CommitFilesError, Oid};

pub(crate) fn decide_commit_files(
    state: Option<LandingState>,
    integration: &Oid,
    folder: Option<&Oid>,
) -> Result<LandingState, CommitFilesError> {
    let state = resolve_landing_state(state.ok_or(CommitFilesError::NotLanding)?, integration);
    if &state.newest.integration != integration {
        return Err(CommitFilesError::NotLanded { landed: state.newest.integration, integration: integration.clone() });
    }
    if folder != Some(integration) {
        return Err(CommitFilesError::FolderOffTip { folder: folder.cloned(), integration: integration.clone() });
    }
    Ok(state)
}
