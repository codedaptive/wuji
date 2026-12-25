use wuji_types::{Op, PushLease, PushRef, RefMove};

use super::ReleaseRun;
use crate::release::plan::{release_op, RecordStep};

pub(crate) fn push_intent_op(run: &ReleaseRun, remote: &str, refs: &[PushRef], at: u64) -> Op {
    let moves = refs
        .iter()
        .filter_map(|sent| {
            let old = match &sent.lease {
                PushLease::At(id) => Some(id.clone()),
                PushLease::Absent | PushLease::Unleased => None,
            };
            Some(RefMove { refname: sent.refname.clone(), old, new: sent.new.clone()? })
        })
        .collect();
    let write = release_op(&run.op_id, run.records, &run.actor, at, run.version.as_ref(), RecordStep::Write, moves);
    Op {
        key: format!("{}/push/{remote}", write.key),
        reason: format!("{}, push to {remote}", write.reason),
        ..write
    }
}
