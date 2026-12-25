//! left_out_paths: the changed and untracked paths a folder's snapshot leaves out by folder, for `ccwuji status`.

use std::path::PathBuf;

use snapshot::left_out_by_folder;
use wuji_types::StatusPaths;

/// Of `paths`' changed and untracked paths (merged, sorted by path, each once; the conflicted paths are not
/// read), those snapshot's left_out_by_folder leaves out: under `target`, `node_modules` or `.build` at any depth,
/// or under one of `extra_folders` (the config's build dirs). Pure: no git, no file read.
pub fn left_out_paths(paths: &StatusPaths, extra_folders: &[String]) -> Vec<PathBuf> {
    let mut merged: Vec<PathBuf> = paths.changed.iter().chain(&paths.untracked).cloned().collect();
    merged.sort();
    merged.dedup();
    left_out_by_folder(&merged, extra_folders)
}
