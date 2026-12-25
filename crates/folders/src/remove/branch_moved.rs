use wuji_types::{FolderError, Oid};

/// RefMoved naming `branch` and where it is now: nothing was torn down.
pub(crate) fn branch_moved(branch: &str, at: Option<Oid>) -> FolderError {
    FolderError::RefMoved {
        refname: branch.to_string(),
        at,
    }
}
