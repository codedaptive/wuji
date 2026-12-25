use wuji_types::{BranchPush, OpPhase, OpRecord};

pub(crate) fn refused_checkpoint(kind: &str, refname: &str, found: Option<&OpRecord>) -> BranchPush {
    let reason = match found {
        None => format!("{refname} is not a branch"),
        Some(record) => {
            let state = match record.phase {
                OpPhase::Intent => "open",
                OpPhase::Done => "done",
                OpPhase::Failed => "failed",
            };
            format!("the op log already holds {kind} {} for {refname}, {state}; nothing was pushed", record.op_id)
        }
    };
    BranchPush::Failed { reason }
}
