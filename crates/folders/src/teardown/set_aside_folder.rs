use std::path::Path;

use wuji_api::{FileSystem, GitFolder};

use super::{set_aside_unchecked, Teardown};
use wuji_types::{FolderError, SetAside};
use crate::make::remove_locked_worktree;

pub(crate) fn set_aside_folder<G: GitFolder + ?Sized>(
    git: &G,
    fs: &dyn FileSystem,
    common: &Path,
    op_id: &str,
    key: &str,
    teardown: &Teardown,
) -> Result<Option<SetAside>, FolderError> {
    let (None, Some(_)) = (&teardown.gone, &teardown.set_aside) else {
        return remove_locked_worktree(git, fs, &teardown.path, &teardown.admin_dir).map(|()| None);
    };
    let status = git.status_paths(&teardown.path).map_err(FolderError::Git)?;
    let paths = [status.changed, status.untracked, status.conflicted].concat();
    if !paths.is_empty() {
        return Err(FolderError::MoveRefused {
            path: teardown.path.clone(),
            paths,
        });
    }
    set_aside_unchecked(git, fs, common, op_id, key, teardown)
}
