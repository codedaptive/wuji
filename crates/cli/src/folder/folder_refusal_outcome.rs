use wuji_types::FolderError;

pub(crate) fn folder_refusal_outcome(error: &FolderError) -> &'static str {
    match error {
        FolderError::RemovedMeanwhile { .. } => "folder-gone",
        _ => "refused",
    }
}
