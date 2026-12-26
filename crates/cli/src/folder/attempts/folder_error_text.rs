use wuji_types::FolderError;

use verbs::folder::folder_error_why_for;
use verbs::lock::folder_lock_fault_line;

pub(crate) fn folder_error_text(error: &FolderError, own_folder: bool) -> String {
    if let Some(line) = folder_lock_fault_line(error) {
        return line;
    }
    let why = folder_error_why_for(error, own_folder);
    if why.is_empty() {
        return error.to_string();
    }
    why.join("; ")
}
