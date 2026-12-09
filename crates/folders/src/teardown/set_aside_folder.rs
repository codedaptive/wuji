//! set_aside_folder: step 3 of the teardown's order for one folder: a present folder set aside, then its entry
//! removed (SPEC-folders WO-folders-8 "The teardown's order", "Set aside").
//! No unit test: it runs git, writes files and renames the folder. The set-aside ZITs in tests/folders/ cover a clean
//! folder set aside and its entry removed, an untracked file refused with the folder, its entry and its lock file as
//! they were, and a folder whose git dir holds `modules` removed in place.

use std::path::Path;

use gitio::Git;

use super::{set_aside_file, set_aside_path, write_set_aside_record, SetAside, SetAsideRecord, Teardown};
use crate::make::{remove_locked_worktree, FolderError};

/// Removes `teardown`'s folder, setting it aside when it is present and named (`set_aside` Some), for the op
/// `op_id` with `key`. A gone or unnamed folder is removed in place by remove_locked_worktree, Ok(None). A named,
/// present one, in this order:
/// - git's refusals first, nothing touched: any changed, untracked or conflicted path (gitio status_paths) is
///   MoveRefused naming the folder and those paths;
/// - a folder whose index records a nested repository (gitio nested_pins) or whose git dir holds `modules` is
///   removed in place, Ok(None), so git's own refusal of a submodule stands;
/// - the record file is written (write_set_aside_record); a record it cannot write is removed in place;
/// - the folder is renamed to set_aside_path; a rename that fails drops the file and removes the folder in place;
/// - remove_locked_worktree removes the entry (the root is gone, so git removes only the entry). On its refusal the
///   folder is renamed back and the file removed, and the refusal returned; a rename back that fails still removes
///   the file, so no sweep deletes a folder whose entry stands, and is Io naming the set-aside path.
///
/// Answers the folder set aside and its record file.
pub(crate) fn set_aside_folder(
    git: &Git,
    common: &Path,
    op_id: &str,
    key: &str,
    teardown: &Teardown,
) -> Result<Option<SetAside>, FolderError> {
    let in_place = || remove_locked_worktree(git, &teardown.path, &teardown.admin_dir).map(|()| None);
    let (None, Some(name)) = (&teardown.gone, &teardown.set_aside) else {
        return in_place();
    };
    let status = git.status_paths(&teardown.path).map_err(FolderError::Git)?;
    let paths = [status.changed, status.untracked, status.conflicted].concat();
    if !paths.is_empty() {
        return Err(FolderError::MoveRefused {
            path: teardown.path.clone(),
            paths,
        });
    }
    let pins = git.nested_pins(&teardown.path).map_err(FolderError::Git)?;
    if !pins.is_empty() || teardown.admin_dir.join("modules").exists() {
        return in_place();
    }
    let set_aside = set_aside_path(&teardown.path, name);
    let record = SetAsideRecord {
        op_id: op_id.to_string(),
        key: key.to_string(),
        folder: teardown.path.clone(),
        set_aside: set_aside.clone(),
    };
    if !write_set_aside_record(common, name, &record)? {
        return in_place();
    }
    let file = set_aside_file(common, name);
    if std::fs::rename(&teardown.path, &set_aside).is_err() {
        // A file left here names a path that does not exist, which sweep_set_aside only drops.
        let _ = std::fs::remove_file(&file);
        return in_place();
    }
    if let Err(refusal) = remove_locked_worktree(git, &teardown.path, &teardown.admin_dir) {
        return Err(put_back(&teardown.path, &set_aside, &file, refusal));
    }
    Ok(Some(SetAside { path: set_aside, file }))
}

/// Renames the folder at `set_aside` back to `path` and removes its record `file` whatever the rename did, so no
/// sweep deletes a folder whose entry stands. Answers `refusal`, or Io naming `set_aside` when the rename failed.
fn put_back(path: &Path, set_aside: &Path, file: &Path, refusal: FolderError) -> FolderError {
    let back = std::fs::rename(set_aside, path);
    // Not reported: once the folder is back, a file left names a path that does not exist, which sweep_set_aside
    // only drops. A file left while the rename back failed is the one case sweep could delete a folder whose entry
    // stands; the answer then names the set-aside path.
    let _ = std::fs::remove_file(file);
    match back {
        Ok(()) => refusal,
        Err(source) => FolderError::Io {
            path: set_aside.to_path_buf(),
            source,
        },
    }
}
