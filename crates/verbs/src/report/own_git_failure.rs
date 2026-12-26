use std::path::Path;

use wuji_types::GitError;

use super::{failure_report, git_folder_gone, Report};

pub fn own_git_failure(verb: &str, error: &GitError, own: Option<&Path>, what: &str) -> Report {
    own.and_then(|own| git_folder_gone(verb, error, own, Vec::new())).unwrap_or_else(|| failure_report(verb, what))
}
