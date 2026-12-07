//! walk_up: lstat each ancestor of a missing root, nearest first, until one answers.
//! No unit test: it asks the filesystem. Covered by the ZITs in tests/folders/presence.rs.

use std::io::ErrorKind;
use std::path::Path;

use super::{volume_of, WalkAnswer};

/// Each ancestor is a prefix of `root` as given, never canonicalized; not found moves on to the next one up, and
/// the walk stops at an empty path.
pub(crate) fn walk_up(root: &Path) -> WalkAnswer {
    for ancestor in root.ancestors().skip(1).take_while(|a| !a.as_os_str().is_empty()) {
        let failed = |e: std::io::Error| WalkAnswer::Failed {
            path: ancestor.to_path_buf(),
            why: e.to_string(),
        };
        match std::fs::symlink_metadata(ancestor) {
            Err(e) if e.kind() == ErrorKind::NotFound => continue,
            Err(e) => return failed(e),
            Ok(_) => {
                return match volume_of(ancestor) {
                    Ok(volume) => WalkAnswer::Ancestor {
                        path: ancestor.to_path_buf(),
                        volume,
                    },
                    Err(e) => failed(e),
                }
            }
        }
    }
    WalkAnswer::NoAncestor
}
