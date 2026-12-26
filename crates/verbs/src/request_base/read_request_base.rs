use wuji_api::{FileSystem, FolderRecords};
use wuji_types::RecordedBase;

use super::{gone_or_failed, BaseReadError};
use crate::context::FolderContext;
use crate::folder::folder_error_why;

pub fn read_request_base<F: FolderRecords + ?Sized>(
    folders: &F,
    fs: &dyn FileSystem,
    folder: &FolderContext,
) -> Result<RecordedBase, BaseReadError> {
    folders
        .read_recorded_base(&folder.git_dir)
        .map_err(|error| folder_error_why(&error).join("; "))
        .and_then(|base| {
            base.ok_or_else(|| format!("the folder record of {} is missing", folder.toplevel.display()))
        })
        .map_err(|why| gone_or_failed(fs, &folder.toplevel, why))
}
