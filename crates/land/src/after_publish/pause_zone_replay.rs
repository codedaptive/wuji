use crate::after_publish::write_zone_replay_state;
use std::path::{Path, PathBuf};
use wuji_api::{FileSystem, GitRepo};
use wuji_types::{ZonePauseError, ZoneReplayPause, ZoneReplayState};

pub fn pause_zone_replay<G: ?Sized + GitRepo>(
    git: &G,
    fs: &dyn FileSystem,
    folder: &Path,
    pause: &ZoneReplayPause,
) -> Result<PathBuf, ZonePauseError> {
    let state = ZoneReplayState { pause: pause.clone(), files_written: false, new_tip: None, folder_tree: None };
    write_zone_replay_state(git, fs, folder, &state)
}
