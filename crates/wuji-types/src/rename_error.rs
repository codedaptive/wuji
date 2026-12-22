use std::path::PathBuf;

use crate::{LockError, OplogError};

#[derive(Debug)]
pub enum RenameError {
    BothFolders { old: PathBuf, new: PathBuf },
    FolderNotMoved { old: PathBuf },
    Io {
        path: PathBuf,
        source: std::io::Error,
    },
    Lock(LockError),
    Oplog(OplogError),
}
