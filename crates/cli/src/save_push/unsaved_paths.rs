use std::path::PathBuf;

use gitio::StatusPaths;

pub fn unsaved_paths(paths: &StatusPaths) -> Vec<String> {
    let mut merged: Vec<&PathBuf> = paths.changed.iter().chain(&paths.untracked).collect();
    merged.sort();
    merged.dedup();
    merged.into_iter().map(|path| path.display().to_string()).collect()
}
