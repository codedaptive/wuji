use wuji_types::FolderError;

use crate::report::OutValue;

pub fn folder_error_fields(error: &FolderError) -> Vec<(String, OutValue)> {
    match error {
        FolderError::RemovedMeanwhile { folder } => {
            vec![("folder".to_string(), OutValue::Text(folder.display().to_string()))]
        }
        _ => Vec::new(),
    }
}
