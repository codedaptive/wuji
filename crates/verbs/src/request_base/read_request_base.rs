use wuji_api::FoldersOps;
use wuji_types::RecordedBase;

use crate::context::FolderContext;
use crate::folder::folder_error_why;

pub fn read_request_base<F>(folders: &F, folder: &FolderContext) -> Result<RecordedBase, String>
where
    F: FoldersOps + ?Sized,
{
    folders
        .read_recorded_base(&folder.git_dir)
        .map_err(|error| folder_error_why(&error).join("; "))?
        .ok_or_else(|| format!("the folder record of {} is missing", folder.toplevel.display()))
}
