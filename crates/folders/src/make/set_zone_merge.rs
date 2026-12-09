//! Writes or removes the merge a zone folder's record says its index and files stand on.
//! No unit test: it reads and writes the record file; zone_merge_check_tests covers its refusals.
//! tests/folders/zone_paths.rs covers it in a throwaway repository: a merge written reads back, removing it gives
//! back the record file byte for byte, the merge survives set_zone_paths_waiting and need_waiting, and a request folder is refused
//! with its record unchanged.

use std::path::Path;

use gitio::Git;

use super::{read_record_and_partners, write_folder_record, zone_merge_check, FolderError};
use crate::record::{RecordRead, RecordedBase};

/// Sets the `merge` of the zone folder at `folder`'s record to `merge`, or removes the key with None, keeping
/// every other field, the volume and the partners as read, through write_folder_record (whole or not at all).
/// Writes nothing when the record already says so. Refuses a worktree with no record as NotAFolder, and what
/// zone_merge_check refuses (a request or attempt folder as DifferentFolder; an empty merge, a request partner
/// or a bad zone name as Plan), with nothing written. Moves no ref and touches no file in the folder.
///
/// Takes no lock: the caller holds the join lock of the folder's zone (join-<zone>) while it writes.
pub fn set_zone_merge(git: &Git, folder: &Path, merge: Option<&RecordedBase>) -> Result<(), FolderError> {
    let git_dir = git.git_dir(folder).map_err(FolderError::Git)?;
    let read = read_record_and_partners(&git_dir)?.ok_or_else(|| FolderError::NotAFolder {
        path: folder.to_path_buf(),
        reason: "a worktree with no Wuji folder record".to_string(),
    })?;
    zone_merge_check(folder, &read.record, merge)?;
    if read.merge.as_ref() == merge {
        return Ok(());
    }
    write_folder_record(&git_dir, &RecordRead { merge: merge.cloned(), ..read })
}
