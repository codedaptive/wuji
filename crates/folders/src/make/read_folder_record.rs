use std::path::Path;
use wuji_api::FileSystem;

use super::read_record_and_partners::read_record_and_partners;
use super::FolderError;
use crate::record::FolderRecord;

pub fn read_folder_record(fs: &dyn FileSystem, git_dir: &Path) -> Result<Option<FolderRecord>, FolderError> {
    Ok(read_record_and_partners(fs, git_dir)?.map(|read| read.record))
}
