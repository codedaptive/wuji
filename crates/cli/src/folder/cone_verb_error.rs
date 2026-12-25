//! cone_verb_error: the report of a folders refusal or failure from widen or narrow on a folder whose record was read.

use wuji_types::{FolderError, FolderKind};

use super::{cone_not_a_folder, folder_error_report};
use verbs::report::Report;

/// NotAFolder (the record gone under the lock) is cone_not_a_folder's for `kind`, the kind of the record read
/// before the lock; every other error is folder_error_report's for `sub`.
pub(crate) fn cone_verb_error(sub: &str, error: &FolderError, kind: &FolderKind) -> Report {
    match error {
        FolderError::NotAFolder { path, reason } => cone_not_a_folder(sub, path, reason, Some(kind)),
        other => folder_error_report(sub, other),
    }
}
