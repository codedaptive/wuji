use std::path::Path;

use folders::make::{read_checkout_record, read_folder_record};
use wuji_system::System;
use wuji_types::{FolderError, ListedRecord};

pub(crate) fn read_listed_record(git_dir: &Path) -> Result<Option<ListedRecord>, FolderError> {
    if let Some(record) = read_folder_record(&System, git_dir)? {
        return Ok(Some(ListedRecord::Folder(record)));
    }
    Ok(read_checkout_record(&System, git_dir)?.map(ListedRecord::Checkout))
}
