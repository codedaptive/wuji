use std::path::{Path, PathBuf};

use folders::FolderError;

use super::restore_move_refusal_report;
use crate::folder::{folder_error_owner, folder_error_text, folder_refusal, OWN_FOLDER_OWNER};
use crate::report::{Report, OWN_NOT_A_FOLDER_NEXT};

pub(crate) fn restore_move_refused(
    op_id: &str,
    moved: &[PathBuf],
    folder: &Path,
    refname: &str,
    error: &FolderError,
) -> Report {
    let why = folder_error_text(error, true);
    match error {
        FolderError::NotAFolder { .. } => Report {
            owner: folder_error_owner(error, true),
            ..restore_move_refusal_report(op_id, moved, folder, refname, &why, Some(OWN_NOT_A_FOLDER_NEXT))
        },
        FolderError::MoveRefused { .. } | FolderError::BranchElsewhere { .. } => Report {
            owner: Some(OWN_FOLDER_OWNER.to_string()),
            ..restore_move_refusal_report(op_id, moved, folder, refname, &why, None)
        },
        FolderError::RemovedMeanwhile { .. } => {
            let next = folder_refusal(error, true).map(|(_, next)| next);
            restore_move_refusal_report(op_id, moved, folder, refname, &why, next.as_deref())
        }
        _ => restore_move_refusal_report(op_id, moved, folder, refname, &why, None),
    }
}
