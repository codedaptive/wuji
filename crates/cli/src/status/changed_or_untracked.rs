use std::path::PathBuf;

use wuji_types::StatusPaths;

pub fn changed_or_untracked(paths: &StatusPaths) -> Vec<PathBuf> {
    let mut merged: Vec<PathBuf> = paths.changed.iter().chain(&paths.untracked).cloned().collect();
    merged.sort();
    merged.dedup();
    merged
}
