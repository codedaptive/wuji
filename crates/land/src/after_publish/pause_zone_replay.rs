//! pause_zone_replay: write a zone's paused replay into a folder's git dir. It writes files, so it has no unit test;
//! tests/after_publish_zit (pausing.rs) checks the path it answers, the text it writes in a linked worktree and that
//! a second call replaces it.

use crate::after_publish::{encode_zone_replay_pause, ZonePauseError, ZoneReplayPause};
use crate::guard::write_replacing;
use gitio::Git;
use std::path::{Path, PathBuf};

/// The pause file's name in a folder's own git dir. It is not wuji-join.json, a request join's state.
const PAUSE_FILE: &str = "wuji-zone-replay.json";

/// Writes `pause`, as encode_zone_replay_pause lays it out, to `wuji-zone-replay.json` in `folder`'s own git dir
/// (Git::git_dir: a linked worktree's `.git/worktrees/<name>`, not the common dir), atomically through
/// write_replacing, and answers that file's absolute path. The caller writes it only into a zone folder standing at
/// the zone's tip. A second call replaces the file. A conflicted path that is not UTF-8 is refused as Unencodable
/// before anything is written.
pub fn pause_zone_replay(git: &Git, folder: &Path, pause: &ZoneReplayPause) -> Result<PathBuf, ZonePauseError> {
    let text = encode_zone_replay_pause(pause).map_err(|path| ZonePauseError::Unencodable { path })?;
    let path = git.git_dir(folder).map_err(ZonePauseError::Git)?.join(PAUSE_FILE);
    write_replacing(&path, text.as_bytes(), None).map_err(ZonePauseError::Write)?;
    Ok(path)
}
