//! would_merge: whether a zone's squash merges into integration, by a trial merge, with no receipts.
//! No unit test: it is would_merge_settling with a matcher that matches nothing; would_merge_from_tests covers its
//! answer. tests/squash_zit/would_merge_cases.rs covers it, in a throwaway repository: Yes, and No with the files.

use crate::squash::{would_merge_settling, LandRefs, Squash, SquashError, WouldMerge};
use gitio::Git;
use join::Receipts;
use std::path::Path;

/// would_merge_settling with no receipts: nothing settles, so the answer is the trial merge's alone: Yes when clean,
/// No with the conflicted files.
pub fn would_merge(git: &Git, refs: &LandRefs, squash: &Squash) -> Result<WouldMerge, SquashError> {
    would_merge_settling(git, refs, squash, &Receipts(&|_: &Path| false)).map(|settled| settled.answer)
}
