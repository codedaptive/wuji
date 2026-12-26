use std::path::Path;

use gitio::Git;
use verbs::report::{git_folder_gone, Report};
use verbs::zone_folder_move::ZoneFolderOutcome;
use wuji_api::GitFolder;
use wuji_types::IndexTreeError;

pub(crate) fn zone_move_folder_gone(
    git: &Git,
    folder: &Path,
    outcome: &ZoneFolderOutcome,
    earlier: Vec<String>,
) -> Option<Report> {
    if !matches!(outcome, ZoneFolderOutcome::Failed { .. }) {
        return None;
    }
    match git.index_tree(folder) {
        Err(IndexTreeError::Git(error)) => git_folder_gone("folder", &error, folder, earlier),
        _ => None,
    }
}
