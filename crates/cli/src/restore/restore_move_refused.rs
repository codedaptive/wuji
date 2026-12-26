use std::path::{Path, PathBuf};

use wuji_types::FolderError;

use super::{restore_move_refusal_report, restored_lines};
use crate::folder::folder_error_text;
use crate::upkeep::folders_error_report;
use verbs::folder::folder_error_owner;
use verbs::lock::folder_lock_fault_after;
use verbs::report::{Holder, Report, OWN_NOT_A_FOLDER_NEXT};

pub(crate) fn restore_move_refused(
    op_id: &str,
    moved: &[PathBuf],
    folder: &Path,
    refname: &str,
    error: &FolderError,
) -> Report {
    let refusal = match error {
        FolderError::RemovedMeanwhile { .. } => Some(folders_error_report("restore", error)),
        _ => folder_lock_fault_after("restore", error),
    };
    if let Some(report) = refusal {
        let mut lines = restored_lines(op_id, moved);
        lines.extend(report.lines);
        return Report { lines, ..report };
    }
    let why = folder_error_text(error, true);
    match error {
        FolderError::NotAFolder { .. } => Report {
            owner: folder_error_owner(error, true, Holder::Request),
            ..restore_move_refusal_report(op_id, moved, folder, refname, &why, Some(OWN_NOT_A_FOLDER_NEXT))
        },
        FolderError::MoveRefused { .. } | FolderError::BranchElsewhere { .. } => Report {
            owner: Some(Holder::Request.folder_owner().to_string()),
            ..restore_move_refusal_report(op_id, moved, folder, refname, &why, None)
        },
        _ => restore_move_refusal_report(op_id, moved, folder, refname, &why, None),
    }
}
