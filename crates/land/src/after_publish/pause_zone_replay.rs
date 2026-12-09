//! pause_zone_replay: write a zone's paused replay into a folder's git dir. It writes files, so it has no unit test;
//! tests/after_publish_zit (pausing.rs) checks the path it answers, the text it writes in a linked worktree and that
//! a second call replaces it.

use crate::after_publish::{write_zone_replay_state, ZonePauseError, ZoneReplayPause, ZoneReplayState};
use gitio::Git;
use std::path::{Path, PathBuf};

/// The pause file's name in a folder's own git dir. It is not wuji-join.json, a request join's state.
pub(crate) const PAUSE_FILE: &str = "wuji-zone-replay.json";

/// Writes `pause` as a new replay state (files_written false, no new_tip or folder_tree) to `wuji-zone-replay.json`
/// in `folder`'s own git dir through write_zone_replay_state, and answers that file's absolute path. The caller
/// writes it only into a zone folder standing at the zone's tip. A second call replaces the file. A path that is not
/// UTF-8 is refused as Unencodable before anything is written.
pub fn pause_zone_replay(git: &Git, folder: &Path, pause: &ZoneReplayPause) -> Result<PathBuf, ZonePauseError> {
    let state = ZoneReplayState { pause: pause.clone(), files_written: false, new_tip: None, folder_tree: None };
    write_zone_replay_state(git, folder, &state)
}
