use std::path::Path;

use wuji_types::GitError;

use super::{failure_report, own_git_folder_gone, Report};

pub fn own_git_failure(verb: &str, error: &GitError, own: Option<&Path>, what: &str) -> Report {
    own_git_folder_gone(verb, own, Some(error), Vec::new()).unwrap_or_else(|| failure_report(verb, what))
}
