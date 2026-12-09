//! tear_down_dropped: the step of a folder-drop op, removing the dropped folder without git's refusals of its paths.
//! No unit test: it renames folders and runs git. tests/folders/drop.rs covers it: a present folder set aside (with
//! its files, and with conflict markers while paused on a join) and a gone folder removed in place.

use std::path::Path;

use gitio::Git;

use crate::make::FolderError;
use crate::teardown::{set_aside_unchecked, SetAside, Teardown};

/// Removes each of `folders` in order with set_aside_unchecked for the op `op_id` with `key`: a present folder named
/// for setting aside is set aside and its entry removed; any other is removed in place (remove_locked_worktree). No
/// refusal of changed, untracked or conflicted paths is asked: a dropped folder's work is in its branch tip, or in
/// the snapshot the caller took just before. Answers the folders set aside, in order; stops at the first refusal and
/// returns its error.
pub(crate) fn tear_down_dropped(
    git: &Git,
    common: &Path,
    op_id: &str,
    key: &str,
    folders: &[Teardown],
) -> Result<Vec<SetAside>, FolderError> {
    let mut set_aside = Vec::new();
    for folder in folders {
        set_aside.extend(set_aside_unchecked(git, common, op_id, key, folder)?);
    }
    Ok(set_aside)
}
