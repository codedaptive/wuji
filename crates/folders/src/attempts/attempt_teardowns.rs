//! The teardowns keep_set_aside and drop_attempts_set_aside run for the attempt folders they remove.
//! No unit test: teardown_for reads the record and the filesystem. Covered by tests/folders/attempts_keep.rs and
//! attempts_drop.rs.

use std::path::PathBuf;

use gitio::{Git, Worktree};

use crate::make::FolderError;
use crate::teardown::{teardown_for, Teardown};

/// One Teardown per folder of `remove`, in its order, each from teardown_for on the entry in `worktrees` whose path
/// is that folder exactly. A folder with no such entry is NotAFolder naming it ("git lists no worktree there"),
/// before anything is torn down. An unreachable folder is FolderUnreachable naming it and why, and is never taken as
/// gone; teardown_for's other errors pass through. Nothing is touched.
pub(crate) fn attempt_teardowns(
    git: &Git,
    worktrees: &[Worktree],
    remove: &[PathBuf],
) -> Result<Vec<Teardown>, FolderError> {
    remove
        .iter()
        .map(|folder| {
            let entry = worktrees.iter().find(|w| &w.path == folder).ok_or_else(|| FolderError::NotAFolder {
                path: folder.clone(),
                reason: "git lists no worktree there".to_string(),
            })?;
            teardown_for(git, entry)
        })
        .collect()
}
