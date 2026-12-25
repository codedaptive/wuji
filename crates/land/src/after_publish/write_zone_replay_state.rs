use crate::after_publish::{encode_zone_replay_state, PAUSE_FILE};
use std::path::{Path, PathBuf};
use wuji_api::{FileSystem, GitRepo};
use wuji_types::{GuardError, ZonePauseError, ZoneReplayState};

pub(crate) fn write_zone_replay_state<G: ?Sized + GitRepo>(
    git: &G,
    fs: &dyn FileSystem,
    folder: &Path,
    state: &ZoneReplayState,
) -> Result<PathBuf, ZonePauseError> {
    let text = encode_zone_replay_state(state).map_err(|path| ZonePauseError::Unencodable { path })?;
    let path = git.git_dir(folder).map_err(ZonePauseError::Git)?.join(PAUSE_FILE);
    fs.write_whole(&path, text.as_bytes())
        .map_err(|error| ZonePauseError::Write(GuardError::Io { path: path.clone(), error }))?;
    Ok(path)
}
