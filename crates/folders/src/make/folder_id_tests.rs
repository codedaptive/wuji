// codechi:test zut
#[cfg(unix)]
use std::{ffi::OsStr, os::unix::ffi::OsStrExt};
#[cfg(windows)]
use std::{ffi::OsString, os::windows::ffi::OsStringExt};
use std::path::Path;

use super::folder_id;
use wuji_types::FolderError;

#[test]
fn folder_id_uses_the_admin_directory_name() {
    let mut failures = Vec::new();
    for (dir, expected) in [
        (Path::new("/repo/.git/worktrees/A"), Some("A")),
        (Path::new(&"a".repeat(101)), Some("x-1b001823baf41553bf6809ee06cbead0")),
        (Path::new("café"), Some("x-4b38eb0ac183d94f70814abce2e7f149")),
        (Path::new("/"), None),
        #[cfg(unix)]
        (Path::new(OsStr::from_bytes(b"\xff")), None),
        #[cfg(windows)]
        (Path::new(&OsString::from_wide(&[0xd800])), None),
    ] {
        match (folder_id(dir), expected) {
            (Ok(id), Some(name)) if id == name => {}
            (Err(FolderError::NotAFolder { path, .. }), None) if path == dir => {}
            (actual, _) => failures.push(format!("{dir:?}: expected {expected:?}, got {actual:?}")),
        }
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}
