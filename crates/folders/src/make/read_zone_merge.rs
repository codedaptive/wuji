use std::path::Path;
use wuji_api::FileSystem;

use super::read_record_and_partners;
use wuji_types::{FolderError, RecordedBase};

pub fn read_zone_merge(fs: &dyn FileSystem, git_dir: &Path) -> Result<Option<RecordedBase>, FolderError> {
    Ok(read_record_and_partners(fs, git_dir)?.and_then(|read| read.merge))
}
