use std::path::Path;

use verbs::report::Report;
use wuji_types::FolderError;

use super::folders_error_report;
use crate::folder::own_folder_gone;

pub(crate) fn own_folders_error_report(verb: &str, error: &FolderError, own: &Path, earlier: Vec<String>) -> Report {
    own_folder_gone(verb, error, own, earlier).unwrap_or_else(|| folders_error_report(verb, error))
}
