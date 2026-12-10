//! delete_set_aside: step 6 of the teardown's order for one folder set aside (SPEC-folders WO-folders-8 "Set
//! aside").
//! No unit test: it deletes files. The set-aside ZITs in tests/folders/ cover a folder deleted with its file, and one
//! whose deletion was cut short deleted by sweep_set_aside.

use std::io::ErrorKind;
use std::path::Path;

/// Deletes the set-aside folder at `path` without following a link out of it, then its record `file`. `path` is
/// read with symlink_metadata: a link or a file is removed as itself, a directory with remove_dir_all, which
/// removes links inside it as links. Ok(true): this call deleted the folder; Ok(false): it was already gone, which
/// counts as deleted. A record file already gone is fine. Any other failure is Err with why, and the file is left so
/// sweep_set_aside tries again.
pub(crate) fn delete_set_aside(path: &Path, file: &Path) -> Result<bool, String> {
    let removed = match std::fs::symlink_metadata(path) {
        Ok(meta) if meta.is_dir() => std::fs::remove_dir_all(path),
        Ok(_) => std::fs::remove_file(path),
        Err(e) => Err(e),
    };
    let deleted = match removed {
        Ok(()) => true,
        Err(e) if e.kind() == ErrorKind::NotFound => false,
        Err(e) => return Err(e.to_string()),
    };
    match std::fs::remove_file(file) {
        Err(e) if e.kind() != ErrorKind::NotFound => {
            Err(format!("its record file {} could not be removed: {e}", file.display()))
        }
        _ => Ok(deleted),
    }
}
