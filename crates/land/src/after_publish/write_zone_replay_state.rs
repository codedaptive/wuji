//! write_zone_replay_state: write a zone's replay state into a folder's git dir. It writes files, so it has no unit
//! test; tests/after_publish_zit (pausing.rs, through pause_zone_replay) checks the path it answers, the text it
//! writes in a linked worktree and that a second call replaces it.

use crate::after_publish::{encode_zone_replay_state, ZonePauseError, ZoneReplayState, PAUSE_FILE};
use crate::guard::write_replacing;
use gitio::Git;
use std::path::{Path, PathBuf};

/// Writes `state`, as encode_zone_replay_state lays it out, to PAUSE_FILE in `folder`'s own git dir (Git::git_dir: a
/// linked worktree's `.git/worktrees/<name>`, not the common dir), atomically through write_replacing, and answers
/// that file's absolute path. A second call replaces the file. A path that is not UTF-8 is refused as Unencodable
/// before anything is written.
pub(crate) fn write_zone_replay_state(
    git: &Git,
    folder: &Path,
    state: &ZoneReplayState,
) -> Result<PathBuf, ZonePauseError> {
    let text = encode_zone_replay_state(state).map_err(|path| ZonePauseError::Unencodable { path })?;
    let path = git.git_dir(folder).map_err(ZonePauseError::Git)?.join(PAUSE_FILE);
    write_replacing(&path, text.as_bytes(), None).map_err(ZonePauseError::Write)?;
    Ok(path)
}
