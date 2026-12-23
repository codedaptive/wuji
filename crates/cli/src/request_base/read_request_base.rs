use wuji_system::System;
use folders::{read_recorded_base, RecordedBase};

use crate::context::FolderContext;
use crate::folder::folder_error_why;

pub(crate) fn read_request_base(folder: &FolderContext) -> Result<RecordedBase, String> {
    read_recorded_base(&System, &folder.git_dir)
        .map_err(|error| folder_error_why(&error).join("; "))?
        .ok_or_else(|| format!("the folder record of {} is missing", folder.toplevel.display()))
}
