use std::path::Path;

use wuji_types::{FolderError, FolderKind};

use crate::folder::{cone_not_a_folder, own_folder_error_report};
use verbs::report::Report;

pub(crate) fn cone_verb_error<'a>(
    sub: &str,
    error: &FolderError,
    own: &Path,
    kind: impl Into<Option<&'a FolderKind>>,
) -> Report {
    match error {
        FolderError::NotAFolder { path, reason } => cone_not_a_folder(sub, path, reason, kind.into()),
        other => own_folder_error_report(sub, other, own),
    }
}
