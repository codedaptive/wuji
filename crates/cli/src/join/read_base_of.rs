use verbs::context::FolderContext;
use verbs::folder::folder_error_why;
use verbs::request_base::read_request_base;
use wuji_api::FoldersOps;
use wuji_types::{ListedRecord, RecordedBase};

pub(crate) fn read_base_of<F: FoldersOps>(folders: &F, folder: &FolderContext) -> Result<RecordedBase, String> {
    if let ListedRecord::Folder(_) = &folder.record {
        return read_request_base(folders, folder);
    }
    folders
        .read_checkout_record(&folder.git_dir)
        .map_err(|error| folder_error_why(&error).join("; "))?
        .map(|record| RecordedBase { base: record.base, partners: Vec::new() })
        .ok_or_else(|| format!("the checkout record of {} is missing", folder.toplevel.display()))
}
