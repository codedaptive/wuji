use wuji_types::StatusPaths;

use crate::status::changed_or_untracked;

pub fn unsaved_paths(paths: &StatusPaths) -> Vec<String> {
    changed_or_untracked(paths).into_iter().map(|path| path.display().to_string()).collect()
}
