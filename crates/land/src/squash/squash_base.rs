//! squash_base: where a squash starts, the merge base of origin's tip and the commit it squashes.
//! No unit test: it runs git. In a throwaway repository, squash_bounds reads the base here on every
//! squash_with_commit_hooks_settling call, covered by tests/squash_zit/squash_cases.rs, message_cases.rs,
//! commit_hook_cases.rs, resquash.rs and tests/withdraw_zit/withdraw_cases.rs.

use crate::squash::SquashError;
use gitio::{Git, Oid};

/// The merge base of `origin` and `source`. Commits with no merge base are SquashError::Unrelated naming both; a
/// git failure is SquashError::Git.
pub(crate) fn squash_base(git: &Git, origin: &Oid, source: &Oid) -> Result<Oid, SquashError> {
    git.merge_base(origin, source)
        .map_err(SquashError::Git)?
        .ok_or_else(|| SquashError::Unrelated { origin: origin.clone(), source: source.clone() })
}
