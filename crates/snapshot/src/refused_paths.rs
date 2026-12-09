//! refused_paths: the save check over a save's changed paths (SPEC-snapshot WO-snapshot-3, "The save check";
//! SPEC-cli 02). Its tests are in refused_paths_tests.rs; tests/snapshot/save_rule_cases.rs gets its refusals through
//! save and save_from_snapshot. Its callers are save_snapshot_onto and the cli's absorb (run_absorb).

use crate::at_or_under::at_or_under;
use crate::named_roots::named_roots;
use crate::refusing_pattern::refusing_pattern;
use crate::{RefusedPath, SaveRule, SavedChange, SavedPath};

/// The paths of `saved` that `rule` refuses, in `saved`'s order. A path at or under a `named` path with its `.` parts
/// dropped (named_roots) passes, so a named `.` passes every path. Else, when
/// `allowed` is not empty and the path is not at or under it, the why is "outside the request's paths" (this check
/// comes first). Else an added or modified path that refusing_pattern refuses has the why "matches <pattern>"; a
/// deletion is never checked against the patterns. Every other path passes.
/// Public: save_snapshot_onto (save) calls it, and so does the cli's `ccwuji absorb` (run_absorb) (SPEC-snapshot
/// WO-snapshot-3; SPEC-cli 02).
pub fn refused_paths(rule: &SaveRule, saved: &[SavedPath]) -> Vec<RefusedPath> {
    let named = named_roots(&rule.named);
    saved
        .iter()
        .filter(|entry| !at_or_under(&entry.path, &named))
        .filter_map(|entry| {
            let why = if !rule.allowed.is_empty() && !at_or_under(&entry.path, &rule.allowed) {
                "outside the request's paths".to_string()
            } else if entry.change == SavedChange::Deleted {
                return None;
            } else {
                format!("matches {}", refusing_pattern(&rule.refuse, &entry.path)?)
            };
            Some(RefusedPath { path: entry.path.clone(), why })
        })
        .collect()
}
