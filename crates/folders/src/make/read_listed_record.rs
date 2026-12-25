use std::path::Path;

use wuji_api::FileSystem;
use wuji_types::{FolderError, ListedRecord};

use super::{read_checkout_read, read_record_and_partners};

pub(crate) fn read_listed_record(
    fs: &dyn FileSystem, git_dir: &Path,
) -> Result<Option<(ListedRecord, Option<u64>)>, FolderError> {
    if let Some(read) = read_record_and_partners(fs, git_dir)? {
        return Ok(Some((ListedRecord::Folder(read.record), read.volume)));
    }
    Ok(read_checkout_read(fs, git_dir)?.map(|read| (ListedRecord::Checkout(read.record), read.volume)))
}
