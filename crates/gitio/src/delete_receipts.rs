//! delete_receipts: deletes the receipts in a folder move's way, for folder_move_past_identical_untracked. It touches
//! the filesystem, so it has no unit tests; the ZIT tests/typed/folder_move_receipts.rs covers it.

use std::io::ErrorKind;
use std::path::{Path, PathBuf};
use wuji_types::GitError;

/// Deletes each of `paths` (from the working copy's top, `top`) that is a file or a link; a link is deleted as a link,
/// never followed. A directory is left, so it stays in the way. A path already gone counts as deleted, so a repeat
/// after a kill finishes the work. Any other io failure is a GitError naming the path; paths before it stay deleted.
pub(crate) fn delete_receipts(top: &Path, paths: &[PathBuf]) -> Result<(), GitError> {
    for path in paths {
        let file = top.join(path);
        let deleted = std::fs::symlink_metadata(&file).and_then(|metadata| match metadata.is_dir() {
            true => Ok(()),
            false => std::fs::remove_file(&file),
        });
        match deleted {
            Err(error) if error.kind() != ErrorKind::NotFound => {
                return Err(GitError::refusal(
                    Vec::new(),
                    format!("could not delete receipt {}: {error}", path.display()),
                ));
            }
            _ => {}
        }
    }
    Ok(())
}
