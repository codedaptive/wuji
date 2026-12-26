use std::path::Path;

use wuji_types::GitError;

use super::{folder_gone_report, Report};

pub fn git_folder_gone(verb: &str, error: &GitError, own: &Path, earlier: Vec<String>) -> Option<Report> {
    (error.is_no_folder() == Some(own)).then(|| folder_gone_report(verb, own, earlier))
}
