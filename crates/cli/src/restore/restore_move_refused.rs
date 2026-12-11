//! restore_move_refused: the report of a folder `ccwuji restore` could not move with its restored ref, from
//! folders' move error.

use std::path::{Path, PathBuf};

use folders::FolderError;

use super::restore_move_refusal_report;
use crate::folder::{folder_error_owner, folder_error_text, OWN_FOLDER_OWNER};
use crate::report::{Report, OWN_NOT_A_FOLDER_NEXT};

/// restore_move_refusal_report with `error` as folder_error_text gives it for the own folder: each folder restore
/// moves is a Wuji folder it found on one of its refs, so a NotAFolder is about that folder, never a path in the way
/// (SPEC-cli 01, "A folder that is not a Wuji folder"). Files in the way (MoveRefused) and a branch at neither tip of
/// the move (BranchElsewhere) are owned by this request's folder, as join's move refusals are. NotAFolder's owner is
/// folder_error_owner's for the own folder (this request) and its next is OWN_NOT_A_FOLDER_NEXT. Every other error has
/// no owner; every error but NotAFolder keeps the report's repeat next.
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
        _ => restore_move_refusal_report(op_id, moved, folder, refname, &why, None),
    }
}
