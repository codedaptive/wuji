use wuji_types::StatusPaths;

use crate::status::{changed_or_untracked, left_out_paths};

pub fn unsaved_paths(paths: &StatusPaths, excludes: &[String]) -> Vec<String> {
    let left_out = left_out_paths(paths, excludes);
    changed_or_untracked(paths)
        .into_iter()
        .filter(|path| !left_out.contains(path))
        .map(|path| path.display().to_string())
        .collect()
}
