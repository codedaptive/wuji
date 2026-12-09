//! committed_paths: which of a save's changed paths its commit takes (SPEC-snapshot WO-snapshot-3, "Named paths
//! only"). Its tests are in committed_paths_tests.rs; tests/snapshot/save_rule_cases.rs gets its choice through save
//! and save_from_snapshot. Its caller is save_snapshot_onto.

use crate::at_or_under::at_or_under;
use crate::named_roots::named_roots;
use crate::SavedPath;
use std::path::PathBuf;

/// The entries of `saved` the commit takes, in `saved`'s order: every one when `named` is empty (the snapshot's whole
/// tree is committed), else only those at or under a `named` path with its `.` parts dropped (named_roots), so a named
/// folder takes what is under it and `.` takes every path.
pub(crate) fn committed_paths(saved: Vec<SavedPath>, named: &[PathBuf]) -> Vec<SavedPath> {
    if named.is_empty() {
        return saved;
    }
    let roots = named_roots(named);
    saved.into_iter().filter(|entry| at_or_under(&entry.path, &roots)).collect()
}
