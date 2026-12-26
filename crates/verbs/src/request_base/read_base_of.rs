use wuji_api::{FileSystem, FolderRecords};
use wuji_types::{ListedRecord, RecordedBase};

use super::{gone_or_failed, read_request_base, BaseReadError};
use crate::context::FolderContext;
use crate::folder::folder_error_why;

pub fn read_base_of<F: FolderRecords + ?Sized>(
    folders: &F,
    fs: &dyn FileSystem,
    folder: &FolderContext,
) -> Result<RecordedBase, BaseReadError> {
    match &folder.record {
        ListedRecord::Folder(_) => read_request_base(folders, fs, folder),
        ListedRecord::Checkout(_) => folders
            .read_checkout_record(&folder.git_dir)
            .map_err(|error| folder_error_why(&error).join("; "))
            .and_then(|record| {
                record.ok_or_else(|| format!("the checkout record of {} is missing", folder.toplevel.display()))
            })
            .map(|record| RecordedBase { base: record.base, partners: Vec::new() })
            .map_err(|why| gone_or_failed(fs, &folder.toplevel, why)),
    }
}
