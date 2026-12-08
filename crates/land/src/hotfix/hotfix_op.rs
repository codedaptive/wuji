//! hotfix_op: the one op a hotfix moves its local branches with: step 2's `publish-hotfix` and the catch-up's
//! `publish-hotfix-fetched` (SPEC-land 11). hotfix_op_tests covers it.

use crate::landing::integration_op;
use crate::squash::LandRefs;
use gitio::Oid;
use oplog::{ChangeId, Op, RefMove};

/// Kind `kind`, built as integration_op builds it for `refs/heads/<origin_branch>` from `old` to `new` (key
/// `<kind>:refs/heads/<origin_branch>:<old>:<new>:<op_id>`, so each attempt is its own op). When `follows`,
/// `refs/heads/<integration_branch>` moves from `old` to `new` in the same op, listed second, and the reason names
/// that move too.
// Nine arguments: each is one field of the op or of its key and reason, as integration_op's eight are.
#[allow(clippy::too_many_arguments)]
pub(crate) fn hotfix_op(
    kind: &str,
    refs: &LandRefs,
    old: &Oid,
    new: &Oid,
    follows: bool,
    change_id: &ChangeId,
    op_id: String,
    actor: &str,
    at: u64,
) -> Op {
    let origin_ref = format!("refs/heads/{}", refs.origin_branch);
    let mut op = integration_op(kind, &origin_ref, old, new, change_id, op_id, actor, at);
    if follows {
        let refname = format!("refs/heads/{}", refs.integration_branch);
        op.reason.push_str(&format!(" and {refname} from {old} to {new}"));
        op.moves.push(RefMove { refname, old: Some(old.clone()), new: new.clone() });
    }
    op
}
