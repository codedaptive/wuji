//! read_zone_pause: a zone folder's pause, read from its git dir through land's decode_zone_replay_state.
//! No sibling test: it reads a real file; land's decode_zone_replay_state_tests covers the decoding of its text and
//! the tests in tests/across_kits/zone_pause cover the read.

use std::io::ErrorKind;
use std::path::Path;

use super::{PausedZone, ZONE_PAUSE_FILE};

/// The pause in `<git_dir>/wuji-zone-replay.json` for the zone folder `folder`; Ok(None) when there is no such file.
/// A file that cannot be read, or whose text land's decode_zone_replay_state refuses, is the error, naming the file.
pub(crate) fn read_zone_pause(git_dir: &Path, folder: &Path) -> Result<Option<PausedZone>, String> {
    let path = git_dir.join(ZONE_PAUSE_FILE);
    let text = match std::fs::read_to_string(&path) {
        Ok(text) => text,
        Err(error) if error.kind() == ErrorKind::NotFound => return Ok(None),
        Err(error) => return Err(format!("the zone replay pause {} cannot be read: {error}", path.display())),
    };
    let state = land::decode_zone_replay_state(&text)
        .map_err(|why| format!("the zone replay pause {} cannot be read: {why}", path.display()))?;
    Ok(Some(PausedZone {
        folder: folder.to_path_buf(),
        commit: state.pause.commit,
        origin: state.pause.origin,
        files: state.pause.files,
        resolved: state.pause.resolved,
        files_written: state.files_written,
    }))
}
