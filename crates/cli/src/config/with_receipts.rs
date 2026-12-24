//! with_receipts: the config's `receipts` list (SPEC-cli 01) as join's Receipts matcher, handed to a merge call or
//! a folder move.

use std::path::Path;

use super::Config;

/// Runs `act` with a matcher that answers true for a path the config's `receipts` list matches by
/// snapshot::refusing_pattern (the last matching pattern decides; a `!` pattern unmatches). No list, or an empty
/// one, matches nothing, so the merge call (squash, would-merge, land, after-publish, join, resolve, release, folder
/// request, folder refresh) settles nothing and a folder move (every verb that moves a folder) overwrites nothing.
pub(crate) fn with_receipts<T>(config: &Config, act: impl FnOnce(&wuji_types::Receipts) -> T) -> T {
    let patterns = config.receipts.as_deref().unwrap_or_default();
    let matches = |path: &Path| snapshot::refusing_pattern(patterns, path).is_some();
    act(&wuji_types::Receipts(&matches))
}
