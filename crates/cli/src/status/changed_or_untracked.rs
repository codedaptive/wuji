use std::path::PathBuf;

use gitio::StatusPaths;

pub fn changed_or_untracked(paths: &StatusPaths) -> Vec<PathBuf> {
    let mut merged: Vec<PathBuf> = paths.changed.iter().chain(&paths.untracked).cloned().collect();
    merged.sort();
    merged.dedup();
    merged
}
