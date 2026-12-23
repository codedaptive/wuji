use wuji_types::StatusPaths;
use std::collections::HashSet;
use std::path::PathBuf;

pub(crate) fn formatter_paths(
    status: &StatusPaths,
    saved: &HashSet<PathBuf>,
    files: &HashSet<PathBuf>,
) -> Vec<PathBuf> {
    let mut seen = HashSet::new();
    status
        .changed
        .iter()
        .chain(&status.untracked)
        .filter(|p| saved.contains(*p) && files.contains(*p) && !status.conflicted.contains(*p))
        .filter(|p| seen.insert(*p))
        .cloned()
        .collect()
}
