use crate::join_state_path::join_state_path;
use crate::read_join_state::read_join_state;
use crate::{JoinRunError, PausedJoin};
use std::path::Path;

pub fn paused_join(git_dir: &Path) -> Result<Option<PausedJoin>, JoinRunError> {
    Ok(read_join_state(&join_state_path(git_dir))?.map(|state| PausedJoin {
        commit: state.commit,
        request_tip: state.request_tip,
        files: state.files,
    }))
}
