//! find_paused_zone: the pause of a zone, read from its zone folder.
//! No sibling test: it runs git and reads the folders' records and the pause file; land's
//! decode_zone_replay_state_tests covers the pause's text.

use folders::{FolderKind, FolderRecord};
use gitio::Git;

use super::{read_zone_pause, PausedZone};
use crate::folder_records::read_folder_records;

/// `zone`'s pause, read from its zone folder's git dir: the folder is the first worktree, in git's order, whose
/// record is a Zone record of `zone`; read_folder_records stops there, so only a failure reading a folder before it
/// is the error. No zone folder, or one with no pause file, is Ok(None).
pub(crate) fn find_paused_zone(git: &Git, zone: &str) -> Result<Option<PausedZone>, String> {
    let is_zone_folder = |record: &FolderRecord| record.kind == FolderKind::Zone && record.zone == zone;
    let records = read_folder_records(git, is_zone_folder)?;
    match records.last() {
        Some((path, git_dir, record)) if is_zone_folder(record) => read_zone_pause(git_dir, path),
        _ => Ok(None),
    }
}
