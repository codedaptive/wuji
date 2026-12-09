//! ZonePauseError: why pause_zone_replay wrote no pause file. A declaration only; zone_pause_error_display_tests
//! exercises its texts, zone_pause_error_source_tests its source.

use crate::guard::GuardError;
use gitio::GitError;
use std::path::PathBuf;

/// A pause_zone_replay refusal; the folder's pause file is as it was before the call.
/// Debug only: GuardError is neither Clone nor Eq.
#[derive(Debug)]
pub enum ZonePauseError {
    /// git could not name the folder's git dir.
    Git(GitError),
    /// The atomic write of the pause file failed.
    Write(GuardError),
    /// A conflicted path that is not UTF-8 cannot be written without loss.
    Unencodable { path: PathBuf },
}
