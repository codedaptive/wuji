//! finish_set_aside: step 6 of the teardown's order, deleting the folders a teardown set aside (SPEC-folders
//! WO-folders-8 "The teardown's order", "Set aside").
//! No unit test: it deletes files. The set-aside ZITs in tests/folders/ cover a folder's files gone after the
//! teardown with no set-aside file left.

use super::{delete_set_aside, SetAside, SetAsideLeft};

/// Deletes each of `set_aside` with its record file (delete_set_aside), never following a link out of a folder. The
/// caller runs it once the teardown's op has closed: after its locks for a remove or drop, under its locks for
/// uninit (remove_every_folder). Answers each folder that could not be deleted with why; its file stays, so
/// sweep_set_aside deletes it later. Empty when all went.
pub fn finish_set_aside(set_aside: &[SetAside]) -> Vec<SetAsideLeft> {
    set_aside
        .iter()
        .filter_map(|folder| {
            delete_set_aside(&folder.path, &folder.file).err().map(|why| SetAsideLeft {
                path: folder.path.clone(),
                why,
            })
        })
        .collect()
}
