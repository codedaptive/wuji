//! publish_push_op: the one place publish's and a hotfix's push intent is built.
//! No sibling unit test: every test of it runs gitio's Oid Display and oplog's ChangeId Display through
//! integration_op and the key. Covered by tests/publish_zit (publishing.rs,
//! publish_moves_the_remote_then_the_local_origin_and_cleans_up: the publish-push records and their move) and
//! tests/land_rit/remote_intents.rs (an intent opened under this key form, closed on the repeat);
//! its unit case is an integration test of the crate's public surface: tests/land_rit/owed_ops.rs covers it.
//! push_landing opens the intent with oplog's open_remote_intent and closes it with close_intent; read_push_intent
//! finds it by its key; settle_push_intent closes one left open. push_hotfix and read_hotfix_intent do the same for a
//! hotfix's intent, and settle_hotfix_intent closes one left open.

use crate::landing::integration_op;
use crate::squash::LandRefs;
use gitio::Oid;
use oplog::{ChangeId, Op};

/// Kind `publish-push`, one move: `refs/heads/<origin_branch>` from `expected` to `new`, the remote move the guard's
/// pre-push check allows only when an open intent lists it with the same old and new; push_landing and push_hotfix list the
/// evidence refs' creations after it. Reason as
/// integration_op's. The key is `publish-push:<remote>:refs/heads/<origin_branch>:<expected>:<new>`, without the op
/// id, so a later publish can find an intent left open for this move. Reusing it is safe: oplog's
/// remote-intent check ignores failed records, so a refused push can be tried again, and once a push of expected to
/// new is done the origin moves to new and only ever forward, so that pair does not come back.
pub(crate) fn publish_push_op(
    refs: &LandRefs,
    expected: &Oid,
    new: &Oid,
    change_id: &ChangeId,
    op_id: String,
    actor: &str,
    at: u64,
) -> Op {
    let refname = format!("refs/heads/{}", refs.origin_branch);
    Op {
        key: format!("publish-push:{}:{refname}:{expected}:{new}", refs.remote),
        ..integration_op("publish-push", &refname, expected, new, change_id, op_id, actor, at)
    }
}
