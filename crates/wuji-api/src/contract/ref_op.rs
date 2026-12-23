use crate::LogOps;
use wuji_types::{Oid, Op, RefMove};

pub(crate) fn ref_op(log: &dyn LogOps, name: &str, old: Option<Oid>, new: Oid) -> Op {
    Op {
        op_id: log.new_op_id(),
        key: "move-topic".into(),
        kind: "move".into(),
        actor: "contract".into(),
        reason: "update topic".into(),
        at: log.unix_now(),
        moves: vec![RefMove { refname: name.into(), old, new }],
    }
}
