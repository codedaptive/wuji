use wuji_types::FolderError;

use crate::folder::folder_error_owner;
use verbs::report::{ExitCode, Holder, Report};

pub(crate) fn rewrite_refusal(failed: Report, error: &FolderError, holder: Holder) -> Report {
    let owner = folder_error_owner(error, true, holder);
    match error {
        FolderError::NotAFolder { .. } => Report {
            exit: ExitCode::Refused,
            outcome: "refused".to_string(),
            next: holder.not_a_folder_next().to_string(),
            owner,
            ..failed
        },
        _ => Report { owner, ..failed },
    }
}
