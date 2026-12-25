use wuji_api::FileSystem;
use crate::state_codec::decode_join_state::decode_join_state;
use crate::join_state::JoinState;
use wuji_types::JoinRunError;
use std::io::{Error, ErrorKind};
use std::path::Path;

pub(crate) fn read_join_state(fs: &dyn FileSystem, path: &Path) -> Result<Option<JoinState>, JoinRunError> {
    let state_read = |source| JoinRunError::StateRead { path: path.to_path_buf(), source };
    let Some(bytes) = fs.read(path).map_err(state_read)? else {
        return Ok(None);
    };
    let text = String::from_utf8(bytes).map_err(|error| state_read(Error::new(ErrorKind::InvalidData, error)))?;
    decode_join_state(&text).map(Some).map_err(|reason| JoinRunError::StateCorrupt { path: path.to_path_buf(), reason })
}
