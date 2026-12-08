//! apply_hotfix_op: applies a hotfix's op with the branches it moves protected, so the local origin (and integration
//! with it) only ever moves forward.
//! No unit test: it moves refs through the op log. Covered by tests/hotfix_zit: publishing.rs
//! hotfix_pushes_evidence_and_moves_both_branches_in_one_op (both branches in one done publish-hotfix op), batch.rs
//! in_flight_batch_is_preserved_then_relanded_on_the_hotfix (origin only) and moved_remote.rs
//! evidenced_remote_is_taken_in_without_backing_out (the publish-hotfix-fetched op).

use crate::hotfix::HotfixRun;
use crate::landing::{landing_applied, PublishError};
use oplog::{apply_protected, Op, ProtectedRef};

/// Who the protected moves are made by, as the guard and the log name them.
const BY: &str = "publish-hotfix";

/// apply_protected with `refs/heads/<origin_branch>` protected, and `refs/heads/<integration_branch>` too when
/// integration follows: a move that is not a fast-forward is refused. The answer is landing_applied's (a failed or
/// repeated op is refused), as Land.
pub(crate) fn apply_hotfix_op(run: &HotfixRun<'_>, op: &Op) -> Result<(), PublishError> {
    let mut protected = vec![ProtectedRef { refname: format!("refs/heads/{}", run.refs.origin_branch), by: BY.into() }];
    if run.follows {
        protected.push(ProtectedRef { refname: format!("refs/heads/{}", run.refs.integration_branch), by: BY.into() });
    }
    landing_applied(apply_protected(run.git, run.common, op, &protected)).map_err(PublishError::Land)
}
