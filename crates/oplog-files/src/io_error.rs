use std::io;
use std::path::Path;

use super::LockError;

pub(super) fn io_error(path: &Path, source: io::Error) -> LockError {
    LockError::Io {
        path: path.to_owned(),
        source,
        removed_guards: vec![],
    }
}
