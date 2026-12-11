//! rewrite_refusal: what a failed rewrite of a request folder's record reports, by folders' error.

use folders::FolderError;

use crate::folder::{folder_error_owner, OWN_NOT_A_FOLDER_NEXT};
use crate::report::{ExitCode, Report};

/// `failed` (the failure report rewrite_record_to builds, its lines kept) with folder_error_owner's owner for the own
/// folder, the record being the request folder's. A NotAFolder is a refusal (SPEC-cli 01, "A folder that is not a
/// Wuji folder"): exit 3, outcome "refused", next OWN_NOT_A_FOLDER_NEXT, since a repeat meets the same folder.
pub(crate) fn rewrite_refusal(failed: Report, error: &FolderError) -> Report {
    let owner = folder_error_owner(error, true);
    match error {
        FolderError::NotAFolder { .. } => Report {
            exit: ExitCode::Refused,
            outcome: "refused".to_string(),
            next: OWN_NOT_A_FOLDER_NEXT.to_string(),
            owner,
            ..failed
        },
        _ => Report { owner, ..failed },
    }
}
