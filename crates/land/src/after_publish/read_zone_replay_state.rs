//! read_zone_replay_state: reads a zone folder's wuji-zone-replay.json back into a ZoneReplayState, or None when there
//! is none. No unit test: it reads a real file; decode_zone_replay_state_tests covers its text cases.
//! tests/after_publish_zit (resolving.rs) covers it: every resolve reads the state pause_zone_replay or an earlier
//! resolve wrote, and resolve_repeat_after_op_only_removes_saved_state one written by hand.

use crate::after_publish::{decode_zone_replay_state, ZoneReplayState, ZoneResolveError};
use std::io::ErrorKind;
use std::path::Path;

/// Reads and decodes the state at `path`. No file is None. A file that cannot be read (one that is not UTF-8
/// included) or whose text is not the layout encode_zone_replay_state writes is NotOurs with the reason. Never
/// removes the file.
pub(crate) fn read_zone_replay_state(path: &Path) -> Result<Option<ZoneReplayState>, ZoneResolveError> {
    let not_ours = |reason: String| ZoneResolveError::NotOurs { path: path.to_path_buf(), reason };
    let text = match std::fs::read_to_string(path) {
        Ok(text) => text,
        Err(error) if error.kind() == ErrorKind::NotFound => return Ok(None),
        Err(error) => return Err(not_ours(error.to_string())),
    };
    decode_zone_replay_state(&text).map(Some).map_err(not_ours)
}
