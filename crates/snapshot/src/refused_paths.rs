//! refused_paths: the save check over a save's changed paths (SPEC-snapshot WO-snapshot-3, "The save check";
//! SPEC-cli 02). Its tests are in refused_paths_tests.rs; tests/snapshot/save_rule_cases.rs gets its refusals through
//! save and save_from_snapshot. Its callers are save_snapshot_onto and the cli's absorb (run_absorb).

use crate::at_or_under::at_or_under;
use crate::named_roots::named_roots;
use crate::refusing_pattern::refusing_pattern;
use crate::{RefusedPath, SaveRule, SavedChange, SavedPath};
use std::path::PathBuf;

/// The paths of `saved` that `rule` refuses, in `saved`'s order (SPEC-snapshot WO-snapshot-3, "The save check" and
/// "Named paths only"; SPEC-cli 02). With no `named` path: a path not at or under a non-empty `allowed` has the why
/// "outside the request's paths"; else a deletion passes; else an added or modified path that refusing_pattern
/// refuses has the why "matches <pattern>". With `named` paths, matched with their `.` parts dropped (named_roots):
/// a path not at or under one is not checked, since save commits only those; one that is skips the outside check, a
/// deletion passes, a path equal to a named path passes, and any other meets the patterns as above. A named `.`
/// gives the empty root, which no path equals, so every path under it meets the patterns.
/// Public: save_snapshot_onto (save) calls it, and so does the cli's `ccwuji absorb` (run_absorb).
pub fn refused_paths(rule: &SaveRule, saved: &[SavedPath]) -> Vec<RefusedPath> {
    let roots = named_roots(&rule.named);
    saved
        .iter()
        .filter_map(|entry| {
            let why = if roots.is_empty() { unnamed_why(rule, entry) } else { named_why(rule, &roots, entry) }?;
            Some(RefusedPath { path: entry.path.clone(), why })
        })
        .collect()
}

/// The why for `entry` under a rule with no named path: the outside check first, then the patterns.
fn unnamed_why(rule: &SaveRule, entry: &SavedPath) -> Option<String> {
    if !rule.allowed.is_empty() && !at_or_under(&entry.path, &rule.allowed) {
        return Some("outside the request's paths".to_string());
    }
    pattern_why(rule, entry)
}

/// The why for `entry` under named `roots`: only a path under a root and not named exactly meets the patterns.
fn named_why(rule: &SaveRule, roots: &[PathBuf], entry: &SavedPath) -> Option<String> {
    if !at_or_under(&entry.path, roots) || roots.contains(&entry.path) {
        return None;
    }
    pattern_why(rule, entry)
}

/// "matches <pattern>" for an added or modified path refusing_pattern refuses; a deletion is never checked.
fn pattern_why(rule: &SaveRule, entry: &SavedPath) -> Option<String> {
    if entry.change == SavedChange::Deleted {
        return None;
    }
    Some(format!("matches {}", refusing_pattern(&rule.refuse, &entry.path)?))
}
