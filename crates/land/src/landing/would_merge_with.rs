//! would_merge_with: would_merge_with_settling with a matcher that matches nothing, so no path is settled.
//! No unit test: it answers through would_merge_with_settling, which runs git.
//! tests/squash_zit/would_merge_with_cases.rs covers it, in a throwaway repository: ordered_squashes_merge_cleanly,
//! second_squash_conflicts_with_first_result and preview_leaves_refs_and_reachable_objects_unchanged.

use crate::landing::{would_merge_with_settling, LandError, WouldMergeWith};
use crate::squash::{LandRefs, Squash};
use gitio::Git;
use join::Receipts;
use std::path::Path;

/// would_merge_with_settling's answer with no receipt paths: `squash` then each of `with` merged in order onto
/// integration's tip, Clean when every step merges, else Conflicted naming the first step that does not.
pub fn would_merge_with(
    git: &Git,
    refs: &LandRefs,
    squash: &Squash,
    with: &[Squash],
) -> Result<WouldMergeWith, LandError> {
    Ok(would_merge_with_settling(git, refs, squash, with, &Receipts(&|_: &Path| false))?.answer)
}
