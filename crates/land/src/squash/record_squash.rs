//! record_squash: a hooked squash commit moved onto its squash ref by one op.
//! No unit test: it runs the op log; squash_applied_tests covers its decision. In a throwaway repository,
//! squash_with_commit_hooks_settling records every new squash here, covered by tests/squash_zit/squash_cases.rs,
//! message_cases.rs, commit_hook_cases.rs, resquash.rs and tests/withdraw_zit/withdraw_cases.rs.

use crate::squash::{squash_applied, squash_op, HookedCommitSquashError, NewSquash, SquashAnswer, SquashError};
use gitio::Git;
use oplog::{apply, new_op_id, unix_now};

/// One op by `actor` moves `new.refname` from `new.prior` (None: from absent) to the squash commit: Made with
/// `new.squash`. A git or op-log failure is a SquashError, as Squash.
pub(crate) fn record_squash(git: &Git, new: NewSquash, actor: &str) -> Result<SquashAnswer, HookedCommitSquashError> {
    let common = git.common_dir().map_err(SquashError::Git)?;
    let op = squash_op(&new.refname, new.prior.as_ref(), &new.squash.commit, new_op_id(), actor, unix_now());
    squash_applied(apply(git, &common, &op))?;
    Ok(SquashAnswer::Made(new.squash))
}
