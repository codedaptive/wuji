//! outside_conflicts: the paths a resolution changes that the landing merge did not conflict on (SPEC-land 03, "A
//! landing on a resolution").
//! outside_conflicts_tests covers it.

use std::path::PathBuf;

/// Each path of `changed` that is not one of `files`, in `changed`'s order.
pub(crate) fn outside_conflicts(changed: &[PathBuf], files: &[PathBuf]) -> Vec<PathBuf> {
    changed.iter().filter(|path| !files.contains(path)).cloned().collect()
}
