use std::path::Path;

use wuji_api::FileSystem;
use wuji_types::decode_zone_replay_state;

use super::{PausedZone, ZONE_PAUSE_FILE};

pub fn read_zone_pause(fs: &dyn FileSystem, git_dir: &Path, folder: &Path) -> Result<Option<PausedZone>, String> {
    let path = git_dir.join(ZONE_PAUSE_FILE);
    let unreadable = |why: &str| format!("the zone replay pause {} cannot be read: {why}", path.display());
    let Some(bytes) = fs.read(&path).map_err(|error| unreadable(&error.to_string()))? else {
        return Ok(None);
    };
    let text = std::str::from_utf8(&bytes).map_err(|_| unreadable("stream did not contain valid UTF-8"))?;
    let state = decode_zone_replay_state(text).map_err(|why| unreadable(&why))?;
    Ok(Some(PausedZone {
        folder: folder.to_path_buf(),
        commit: state.pause.commit,
        origin: state.pause.origin,
        files: state.pause.files,
        resolved: state.pause.resolved,
        files_written: state.files_written,
    }))
}
