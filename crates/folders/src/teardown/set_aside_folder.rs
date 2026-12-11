//! set_aside_folder: step 3 of the teardown's order for one folder: git's refusals of its paths asked first, then a
//! present folder set aside and its entry removed by set_aside_unchecked (SPEC-folders WO-folders-8 "The teardown's
//! order", "Set aside").
//! No unit test: it runs git. The set-aside ZITs in tests/folders/ cover a clean folder set aside and its entry
//! removed, an untracked file refused with the folder, its entry and its lock file as they were, and a folder whose
//! git dir holds `modules` left in place by git's refusal; set_aside_status_error.rs covers a status failure, whose
//! Git error names the folder, with the folder and its set-aside files left as they were.

use std::path::Path;

use gitio::Git;

use super::{set_aside_unchecked, SetAside, Teardown};
use crate::make::{remove_locked_worktree, FolderError};

/// Removes `teardown`'s folder, setting it aside when it is present and named (`set_aside` Some), for the op
/// `op_id` with `key`. A gone or unnamed folder is removed in place by remove_locked_worktree, Ok(None). A named,
/// present one asks git's refusals first, nothing touched: any changed, untracked or conflicted path (gitio
/// status_paths) is MoveRefused naming the folder and those paths, and status_paths' own error is Git as gitio
/// answers it: its args begin `-C <folder>` when git gave args or an exit code; an error with neither gets no
/// `-C <folder>` args and keeps its stderr as it is (git unavailable or stopped, a refusal before git, or an answer
/// ccvcslib could not read). Otherwise set_aside_unchecked removes it: in place for a nested repository or `modules`
/// (git's own refusal of `modules` stands), else set aside with its record file and its entry removed.
///
/// Answers the folder set aside and its record file.
pub(crate) fn set_aside_folder(
    git: &Git,
    common: &Path,
    op_id: &str,
    key: &str,
    teardown: &Teardown,
) -> Result<Option<SetAside>, FolderError> {
    let (None, Some(_)) = (&teardown.gone, &teardown.set_aside) else {
        return remove_locked_worktree(git, &teardown.path, &teardown.admin_dir).map(|()| None);
    };
    let status = git.status_paths(&teardown.path).map_err(FolderError::Git)?;
    let paths = [status.changed, status.untracked, status.conflicted].concat();
    if !paths.is_empty() {
        return Err(FolderError::MoveRefused {
            path: teardown.path.clone(),
            paths,
        });
    }
    set_aside_unchecked(git, common, op_id, key, teardown)
}
