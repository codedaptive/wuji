use crate::landing::integration_op;
use crate::squash::LandRefs;
use wuji_types::{ChangeId, Oid, Op, RefMove};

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
