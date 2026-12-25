// codechi:test zut
use std::path::Path;

use super::folder_id;
use wuji_types::FolderError;

#[test]
fn folder_id_uses_the_admin_directory_name() {
    let mut failures = Vec::new();
    for (dir, expected) in [
        ("/repo/.git/worktrees/A", Some("A")),
        (&"a".repeat(101), Some("x-1b001823baf41553bf6809ee06cbead0")),
        ("café", Some("x-4b38eb0ac183d94f70814abce2e7f149")),
        ("/", None),
    ] {
        match (folder_id(Path::new(dir)), expected) {
            (Ok(id), Some(name)) if id == name => {}
            (Err(FolderError::NotAFolder { path, .. }), None) if path == Path::new(dir) => {}
            (actual, _) => failures.push(format!("{dir}: expected {expected:?}, got {actual:?}")),
        }
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}
