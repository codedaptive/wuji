use crate::StatusPaths;
use ccvcslib::WorkingCopyChanges;

pub(crate) fn status_paths_from_changes(changes: WorkingCopyChanges) -> StatusPaths {
    StatusPaths {
        changed: changes.changed,
        untracked: changes.untracked,
        conflicted: changes.conflicted,
    }
}
