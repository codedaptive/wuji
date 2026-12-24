use std::path::PathBuf;

use wuji_types::{left_out_by_folder, StatusPaths};

use super::changed_or_untracked;

pub fn left_out_paths(paths: &StatusPaths, extra_folders: &[String]) -> Vec<PathBuf> {
    left_out_by_folder(&changed_or_untracked(paths), extra_folders)
}
