use wuji_api::FileSystem;
use crate::state_codec::encode_join_state::encode_join_state;
use crate::join_state::JoinState;
use crate::write_join_state::write_join_state;
use wuji_types::JoinRunError;
use std::path::{Path, PathBuf};

pub(crate) fn save_join_state(fs: &dyn FileSystem, git_dir: &Path, state: &JoinState) -> Result<PathBuf, JoinRunError> {
    let text = encode_join_state(state).map_err(JoinRunError::StatePath)?;
    write_join_state(fs, git_dir, &text)
}
