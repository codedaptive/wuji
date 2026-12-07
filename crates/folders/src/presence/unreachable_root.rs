//! unreachable_root: why a folder's root that is there cannot be used, for sweep_refs_named.
//! No unit test: it asks the filesystem. tests/folders/sweeps.rs covers it through sweep_refs_named.

use std::path::Path;

use super::{presence_decision, read_root_answer, Presence, RootAnswer};

/// Some(why) when the root answers but cannot be used (not a folder, or an error other than not found); None for
/// a folder, and None for a root that is not found. Telling a missing folder gone from unreachable needs the
/// volume in its record, which for a missing folder lives in its git dir in the store, a path the worktree list
/// does not give; a missing root is left to the callers' existing handling.
pub(crate) fn unreachable_root(root: &Path) -> Option<String> {
    let answer = read_root_answer(root);
    if matches!(answer, RootAnswer::NotFound(_)) {
        return None;
    }
    match presence_decision(root, &answer, None) {
        Presence::Unreachable { why } => Some(why),
        Presence::Present | Presence::Gone { .. } => None,
    }
}
