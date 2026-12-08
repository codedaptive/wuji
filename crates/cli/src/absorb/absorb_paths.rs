//! absorb_paths: which of the snapshot's changed paths absorb may fold, and which save's rule leaves (SPEC-cli 02,
//! "ccwuji absorb"). absorb_paths_tests covers it.

use ::join::Left;
use snapshot::{RefusedPath, SavedPath};

/// The paths of `saved` that `refused` does not name, in `saved`'s order, for join to fold; and one Left per refused
/// path, in `refused`'s order, the whole path (start and count None) with the rule's why.
pub(crate) fn absorb_paths(saved: &[SavedPath], refused: &[RefusedPath]) -> (Vec<String>, Vec<Left>) {
    let fold = saved
        .iter()
        .filter(|entry| !refused.iter().any(|one| one.path == entry.path))
        .map(|entry| entry.path.display().to_string())
        .collect();
    let left = refused
        .iter()
        .map(|one| Left { path: one.path.display().to_string(), start: None, count: None, why: one.why.clone() })
        .collect();
    (fold, left)
}
