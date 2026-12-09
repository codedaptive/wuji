//! squash_with_commit_hooks: a zone's changes squashed onto origin as one commit at `refs/wuji/squash/<zone>`, with
//! no receipts.
//! No unit test: it is squash_with_commit_hooks_settling with a matcher that matches nothing; that form's decisions
//! are covered by its unit tests, and tests/squash_zit (squash_cases.rs, message_cases.rs, resquash.rs and
//! commit_hook_cases.rs) covers it in a throwaway repository.

use crate::squash::{squash_with_commit_hooks_settling, HookedCommitSquashError, LandRefs, SquashAnswer};
use gitio::Git;
use join::Receipts;
use std::path::Path;

/// squash_with_commit_hooks_settling with no receipts: nothing settles, so the answer is the squash alone, made and
/// refused as that form says.
pub fn squash_with_commit_hooks(
    git: &Git,
    refs: &LandRefs,
    zone: &str,
    actor: &str,
    message: Option<&str>,
) -> Result<SquashAnswer, HookedCommitSquashError> {
    squash_with_commit_hooks_settling(git, refs, zone, actor, message, &Receipts(&|_: &Path| false))
        .map(|settled| settled.answer)
}
