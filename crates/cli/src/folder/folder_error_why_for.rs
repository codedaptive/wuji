//! Why a folders refusal happened, in the words for whose folder it is about: the verb's own request or
//! attempt folder, or a path in the way of a folder being made.

use folders::FolderError;

use super::folder_error_why;

/// NotAFolder on the verb's own folder (`own_folder`, as folder_refusal and folder_error_owner take it) is
/// "<path> is not a Wuji folder: <reason>", the words run_folder_remove prints for the path it is given: that folder
/// is not in anyone's way. Every other case, NotAFolder on a path in the way included, is folder_error_why's lines.
pub(crate) fn folder_error_why_for(error: &FolderError, own_folder: bool) -> Vec<String> {
    match error {
        FolderError::NotAFolder { path, reason } if own_folder => {
            vec![format!("{} is not a Wuji folder: {reason}", path.display())]
        }
        other => folder_error_why(other),
    }
}
