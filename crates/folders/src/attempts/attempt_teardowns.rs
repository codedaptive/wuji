use std::path::PathBuf;

use wuji_api::FileSystem;
use wuji_types::{FolderError, Worktree};

use crate::make::{checkout_refusal, not_a_folder, read_checkout_read};
use crate::teardown::{teardown_for, Teardown};

pub(crate) fn attempt_teardowns(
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
            if let Some(admin_dir) = &entry.admin_dir {
                if read_checkout_read(fs, admin_dir)?.is_some() {
                    return Err(checkout_refusal(folder));
                }
            }
            teardown_for(fs, entry)
        })
        .collect()
}
