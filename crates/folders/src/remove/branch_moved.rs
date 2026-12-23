//! branch_moved: the refusal for a remove or drop whose branch is no longer where it was read.
//! No unit test: it only builds the error. tests/folders/removal.rs covers it through remove_set_aside.

use wuji_types::Oid;

use crate::make::FolderError;

/// RefMoved naming `branch` and where it is now: nothing was torn down.
pub(crate) fn branch_moved(branch: &str, at: Option<Oid>) -> FolderError {
    FolderError::RefMoved {
        refname: branch.to_string(),
        at,
    }
}
