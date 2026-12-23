use std::path::Path;
use wuji_api::FileSystem;

use super::read_record_and_partners::read_record_and_partners;
use super::FolderError;
use crate::record::RecordedBase;

pub fn read_recorded_base(fs: &dyn FileSystem, git_dir: &Path) -> Result<Option<RecordedBase>, FolderError> {
    Ok(read_record_and_partners(fs, git_dir)?.map(|read| RecordedBase { base: read.record.base, partners: read.partners }))
}
