// codechi:test zut
use std::path::Path;

use super::{folder_id, FolderError};

#[test]
fn folder_id_uses_the_admin_directory_name() {
    for (dir, expected) in [("/repo/.git/worktrees/a-2", Some("a-2")), ("/", None)] {
        match (folder_id(Path::new(dir)), expected) {
            (Ok(id), Some(name)) => assert_eq!(id, name, "{dir}"),
            (Err(FolderError::NotAFolder { path, .. }), None) => assert_eq!(path, Path::new(dir)),
            (actual, _) => panic!("{dir}: expected {expected:?}, got {actual:?}"),
        }
    }
}
