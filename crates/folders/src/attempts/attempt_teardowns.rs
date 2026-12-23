use std::path::PathBuf;

use wuji_api::FileSystem;
use wuji_types::Worktree;

use crate::make::{not_a_folder, FolderError};
use crate::teardown::{teardown_for, Teardown};

pub(crate) fn attempt_teardowns<G: ?Sized>(
    git: &G,
    fs: &dyn FileSystem,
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
                    let wanted = fs.realpath_forgiving(folder);
                    worktrees.iter().find(|w| fs.realpath_forgiving(&w.path) == wanted)
                })
                .ok_or_else(|| not_a_folder(folder, "git lists no worktree there"))?;
            teardown_for(git, fs, entry)
        })
        .collect()
}
