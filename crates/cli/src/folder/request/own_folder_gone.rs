use std::path::Path;

use verbs::report::{git_folder_gone, Report};
use wuji_types::FolderError;

pub(crate) fn own_folder_gone(verb: &str, error: &FolderError, own: &Path, earlier: Vec<String>) -> Option<Report> {
    match error {
        FolderError::Git(git) => git_folder_gone(verb, git, own, earlier),
        _ => None,
    }
}
