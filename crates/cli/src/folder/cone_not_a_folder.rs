//! cone_not_a_folder: folder widen's and folder narrow's answer when the path they were given is no folder Wuji made
//! (SPEC-cli 01, "A folder that is not a Wuji folder"), in the words for the kind of record read for it.

use std::path::Path;

use wuji_types::{FolderError, FolderKind};

use super::{folder_error_owner, ZONE_NOT_A_FOLDER_NEXT};
use verbs::folder::folder_error_why_for;
use verbs::report::{ExitCode, Report, OWN_NOT_A_FOLDER_NEXT};

/// Exit 3 "not-a-folder" from `ccwuji folder <sub>`: nothing at `path` is a folder Wuji made, for `reason`. The why
/// is "<path> is not a Wuji folder: <reason>" for every `kind`. With no record read (`kind` None) the path is in
/// nobody's way, since widen and narrow make no folder: owned by whoever gave the path, next to give the sub-verb a
/// folder Wuji made. A request or attempt record read before the lock is the verb's own folder: folder_error_owner's
/// owner and OWN_NOT_A_FOLDER_NEXT. A zone record read before the lock is the zone's folder: the zone's coordinator
/// and ZONE_NOT_A_FOLDER_NEXT.
pub(crate) fn cone_not_a_folder(sub: &str, path: &Path, reason: &str, kind: Option<&FolderKind>) -> Report {
    let error = FolderError::NotAFolder { path: path.to_path_buf(), reason: reason.to_string() };
    let (owner, next) = match kind {
        None => (Some("whoever gave the path".to_string()), format!("give ccwuji folder {sub} a folder Wuji made")),
        Some(FolderKind::Request | FolderKind::Attempt(_)) => {
            (folder_error_owner(&error, true), OWN_NOT_A_FOLDER_NEXT.to_string())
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
