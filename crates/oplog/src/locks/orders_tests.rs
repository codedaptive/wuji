// codechi:test zut
use std::path::Path;

use super::orders::orders;
use super::LockError;

#[test]
fn missing_parent_or_file_name_reports_the_lock_path() {
    for lock in [Path::new(""), Path::new("..")] {
        assert!(matches!(orders(lock), Err(LockError::Io { path, .. }) if path == lock));
    }
}
