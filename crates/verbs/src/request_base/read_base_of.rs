use wuji_api::{FileSystem, FoldersOps};
use wuji_types::{ListedRecord, RecordedBase};

use super::{gone_or_failed, read_request_base, BaseReadError};
use crate::context::FolderContext;
use crate::folder::folder_error_why;

pub fn read_base_of<F: FoldersOps + ?Sized>(
    folders: &F,
    fs: &dyn FileSystem,
    folder: &FolderContext,
) -> Result<RecordedBase, BaseReadError> {
    match &folder.record {
        ListedRecord::Folder(_) => read_request_base(folders, folder),
        ListedRecord::Checkout(_) => match folders.read_checkout_record(&folder.git_dir) {
            Ok(Some(record)) => Ok(RecordedBase { base: record.base, partners: Vec::new() }),
            Ok(None) => Err(format!("the checkout record of {} is missing", folder.toplevel.display())),
            Err(error) => Err(folder_error_why(&error).join("; ")),
        },
    }
    .map_err(|why| gone_or_failed(fs, &folder.toplevel, why))
}
