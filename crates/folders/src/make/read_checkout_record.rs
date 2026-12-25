use std::path::Path;

use wuji_api::FileSystem;
use wuji_types::{CheckoutRecord, FolderError};

use super::read_checkout_read;

pub fn read_checkout_record(fs: &dyn FileSystem, git_dir: &Path) -> Result<Option<CheckoutRecord>, FolderError> {
    Ok(read_checkout_read(fs, git_dir)?.map(|read| read.record))
}
