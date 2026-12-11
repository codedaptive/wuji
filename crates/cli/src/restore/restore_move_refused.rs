//! restore_move_refused: the report of a folder `ccwuji restore` could not move with its restored ref, from
//! folders' move error.

use std::path::{Path, PathBuf};

use folders::FolderError;

use super::restore_move_refusal_report;
use crate::folder::{folder_error_owner, folder_error_text, OWN_NOT_A_FOLDER_NEXT};
use crate::report::Report;

/// restore_move_refusal_report with `error` as folder_error_text gives it for the own folder: each folder restore
/// moves is a Wuji folder it found on one of its refs, so a NotAFolder is about that folder, never a path in the way
/// (SPEC-cli 01, "A folder that is not a Wuji folder"). For NotAFolder the owner is folder_error_owner's for the own
/// folder (this request) and the next is OWN_NOT_A_FOLDER_NEXT; any other error keeps the report's owner and next.
pub(crate) fn restore_move_refused(
    op_id: &str,
    moved: &[PathBuf],
    folder: &Path,
    refname: &str,
    error: &FolderError,
) -> Report {
    let why = folder_error_text(error, true);
    if !matches!(error, FolderError::NotAFolder { .. }) {
        return restore_move_refusal_report(op_id, moved, folder, refname, &why, None);
    }
    Report {
        owner: folder_error_owner(error, true),
        ..restore_move_refusal_report(op_id, moved, folder, refname, &why, Some(OWN_NOT_A_FOLDER_NEXT))
    }
}
