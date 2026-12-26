use std::path::{Path, PathBuf};

use wuji_types::FolderError;

use super::{restore_move_refusal_report, restored_lines};
use crate::folder::{folder_error_owner, folder_error_text, folder_refusal};
use verbs::lock::folder_lock_fault_after;
use verbs::report::{ExitCode, Holder, Report, OWN_NOT_A_FOLDER_NEXT};

pub(crate) fn restore_move_refused(
    op_id: &str,
    moved: &[PathBuf],
    folder: &Path,
    refname: &str,
    error: &FolderError,
) -> Report {
    if let Some(fault) = folder_lock_fault_after("restore", error) {
        let mut lines = restored_lines(op_id, moved);
        lines.extend(fault.lines);
        return Report { lines, ..fault };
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
        FolderError::RemovedMeanwhile { .. } => {
            let mut lines = restored_lines(op_id, moved);
            lines.push(why);
            Report {
                verb: "restore".into(),
                exit: ExitCode::Refused,
                outcome: "refused".into(),
                lines,
                owner: None,
                next: folder_refusal(error, true).map(|(_, next)| next).unwrap_or_default(),
                fields: vec![],
            }
        }
        _ => restore_move_refusal_report(op_id, moved, folder, refname, &why, None),
    }
}
