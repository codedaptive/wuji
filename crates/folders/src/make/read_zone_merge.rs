//! Reads the merge a zone folder's record says its index and files stand on.
//! No unit test: it reads a real file; the record decode tests cover the `merge` key.
//! tests/folders/zone_paths.rs covers it in a throwaway repository: the merge set_zone_merge writes reads back,
//! survives set_zone_paths_waiting and need_waiting, and reads None once set_zone_merge removes it.

use std::path::Path;

use super::{read_record_and_partners, FolderError};
use crate::record::RecordedBase;

/// The `merge` of the record at `git_dir`: None when there is no record file or the record names no merge. A read
/// failure is Io and text that is not a record is Record, both naming the file, as read_record_and_partners.
pub fn read_zone_merge(git_dir: &Path) -> Result<Option<RecordedBase>, FolderError> {
    Ok(read_record_and_partners(git_dir)?.and_then(|read| read.merge))
}
