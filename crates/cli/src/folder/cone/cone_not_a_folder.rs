use std::path::Path;

use wuji_types::{FolderError, FolderKind};

use crate::folder::ZONE_NOT_A_FOLDER_NEXT;
use verbs::folder::{folder_error_owner, folder_error_why_for};
use verbs::report::{ExitCode, Holder, Report, OWN_NOT_A_FOLDER_NEXT};

pub(crate) fn cone_not_a_folder(sub: &str, path: &Path, reason: &str, kind: Option<&FolderKind>) -> Report {
    let error = FolderError::NotAFolder { path: path.to_path_buf(), reason: reason.to_string() };
    let (owner, next) = match kind {
        None => (Some("whoever gave the path".to_string()), format!("give ccwuji folder {sub} a folder Wuji made")),
        Some(FolderKind::Request | FolderKind::Attempt(_)) => {
            (folder_error_owner(&error, true, Holder::Request), OWN_NOT_A_FOLDER_NEXT.to_string())
        }
        Some(FolderKind::Zone) => (Some("the zone's coordinator".to_string()), ZONE_NOT_A_FOLDER_NEXT.to_string()),
    };
    Report {
        verb: "folder".to_string(),
        exit: ExitCode::Refused,
        outcome: "not-a-folder".to_string(),
        lines: folder_error_why_for(&error, true),
        owner,
        next,
        fields: Vec::new(),
    }
}
