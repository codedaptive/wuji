use crate::after_publish::{decode_zone_replay_state, ZoneReplayState, ZoneResolveError};
use std::path::Path;
use wuji_api::FileSystem;

pub(crate) fn read_zone_replay_state(
    fs: &dyn FileSystem,
    path: &Path,
) -> Result<Option<ZoneReplayState>, ZoneResolveError> {
    let not_ours = |reason: String| ZoneResolveError::NotOurs { path: path.to_path_buf(), reason };
    let bytes = match fs.read(path) {
        Ok(Some(bytes)) => bytes,
        Ok(None) => return Ok(None),
        Err(error) => return Err(not_ours(error.to_string())),
    };
    let text = String::from_utf8(bytes).map_err(|_| not_ours("stream did not contain valid UTF-8".to_string()))?;
    decode_zone_replay_state(&text).map(Some).map_err(not_ours)
}
