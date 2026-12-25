use wuji_types::{FolderError, FolderKind};

use super::{cone_not_a_folder, folder_error_report};
use verbs::report::Report;

pub(crate) fn cone_verb_error<'a>(
    sub: &str,
    error: &FolderError,
    kind: impl Into<Option<&'a FolderKind>>,
) -> Report {
    match error {
        FolderError::NotAFolder { path, reason } => cone_not_a_folder(sub, path, reason, kind.into()),
        other => folder_error_report(sub, other),
    }
}
