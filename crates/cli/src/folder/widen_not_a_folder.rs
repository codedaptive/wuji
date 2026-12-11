//! widen_not_a_folder: folder widen's answer when the path it was given is no folder Wuji made (SPEC-cli 01, "A folder
//! that is not a Wuji folder").

use std::path::Path;

use folders::FolderError;

use super::{folder_error_owner, folder_error_why_for, OWN_NOT_A_FOLDER_NEXT};
use crate::report::{ExitCode, Report};

/// Exit 3 "not-a-folder": nothing at `path` is a folder Wuji made, for `reason`. When `own` (the path is a request
/// or attempt folder) the why, owner and next are those of a NotAFolder on the verb's own folder
/// (folder_error_why_for, folder_error_owner, OWN_NOT_A_FOLDER_NEXT). Otherwise the path is in nobody's way, since
/// widen makes no folder: owned by whoever gave the path, next to give widen a folder Wuji made.
pub(crate) fn widen_not_a_folder(path: &Path, reason: &str, own: bool) -> Report {
    let (lines, owner, next) = if own {
        let error = FolderError::NotAFolder { path: path.to_path_buf(), reason: reason.to_string() };
        (folder_error_why_for(&error, true), folder_error_owner(&error, true), OWN_NOT_A_FOLDER_NEXT)
    } else {
        (
            vec![format!("{} is not a Wuji folder: {reason}", path.display())],
            Some("whoever gave the path".to_string()),
            "give ccwuji folder widen a folder Wuji made",
        )
    };
    Report {
        verb: "folder".to_string(),
        exit: ExitCode::Refused,
        outcome: "not-a-folder".to_string(),
        lines,
        owner,
        next: next.to_string(),
        fields: Vec::new(),
    }
}
