//! squash_part_with_commit_hooks: squash_part_with_commit_hooks_settling with a matcher that matches nothing, so
//! no receipt path settles.
//! No unit test: it only passes through to squash_part_with_commit_hooks_settling. Covered by tests/squash_part_zit:
//! not_moved_cases.rs, refusal_cases.rs and reorder_cases.rs.

use crate::squash::LandRefs;
use crate::squash_part::{squash_part_with_commit_hooks_settling, SquashPart, SquashPartAnswer, SquashPartError};
use gitio::Git;
use join::Receipts;
use std::path::Path;

/// squash_part_with_commit_hooks_settling's answer with no receipts: every merge and replay as without them.
pub fn squash_part_with_commit_hooks(
    git: &Git,
    refs: &LandRefs,
    zone: &str,
    part: &SquashPart,
    actor: &str,
    message: Option<&str>,
) -> Result<SquashPartAnswer, SquashPartError> {
    squash_part_with_commit_hooks_settling(git, refs, zone, part, actor, message, &Receipts(&|_: &Path| false))
        .map(|settled| settled.answer)
}
