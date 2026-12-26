use std::path::Path;

use wuji_types::GitError;

use super::{git_folder_gone, Report};

pub fn own_git_folder_gone(
    verb: &str,
    own: Option<&Path>,
    git: Option<&GitError>,
    earlier: Vec<String>,
) -> Option<Report> {
    own.zip(git).and_then(|(own, git)| git_folder_gone(verb, git, own, earlier))
}
