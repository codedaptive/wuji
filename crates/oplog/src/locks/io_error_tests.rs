// codechi:test zut
use std::io::ErrorKind;
use std::path::Path;

use super::io_error::io_error;
use super::LockError;

#[test]
fn ticket_error_keeps_the_path_and_source_without_guard_removals() {
    let lock = Path::new("folders.lock");
    assert!(matches!(
        io_error(lock, ErrorKind::AlreadyExists.into()),
        LockError::Io { path, source, removed_guards }
            if path == lock && source.kind() == ErrorKind::AlreadyExists && removed_guards.is_empty()
    ));
}
