use wuji_types::FolderError;

use super::folder_error_why;

pub fn folder_error_why_for(error: &FolderError, own_folder: bool) -> Vec<String> {
    match error {
        FolderError::NotAFolder { path, reason } if own_folder => {
            vec![format!("{} is not a Wuji folder: {reason}", path.display())]
        }
        other => folder_error_why(other),
    }
}
