use std::path::Path;

use verbs::report::Report;
use wuji_types::FolderError;

use super::own_folder_gone;
use verbs::folder::folder_error_report;

pub(crate) fn own_folder_error_report(sub: &str, error: &FolderError, own: &Path) -> Report {
    own_folder_gone("folder", error, own, Vec::new()).unwrap_or_else(|| folder_error_report(sub, error))
}
