use std::path::PathBuf;

use gitio::{realpath_forgiving, Git, Worktree};

use crate::make::{not_a_folder, FolderError};
use crate::teardown::{teardown_for, Teardown};

pub(crate) fn attempt_teardowns(
    git: &Git,
    worktrees: &[Worktree],
    remove: &[PathBuf],
) -> Result<Vec<Teardown>, FolderError> {
    remove
        .iter()
        .map(|folder| {
            let entry = worktrees
                .iter()
                .find(|w| &w.path == folder)
                .or_else(|| {
                    let wanted = realpath_forgiving(folder);
                    worktrees.iter().find(|w| realpath_forgiving(&w.path) == wanted)
                })
                .ok_or_else(|| not_a_folder(folder, "git lists no worktree there"))?;
            teardown_for(git, entry)
        })
        .collect()
}
