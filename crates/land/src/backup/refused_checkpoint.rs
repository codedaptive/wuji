use super::Checkpoint;
use wuji_types::{OpPhase, OpRecord};

pub(crate) fn refused_checkpoint(refname: &str, found: Option<&OpRecord>) -> Checkpoint {
    let reason = match found {
        None => format!("{refname} is not a request branch"),
        Some(record) => {
            let state = match record.phase {
                OpPhase::Intent => "open",
                OpPhase::Done => "done",
                OpPhase::Failed => "failed",
            };
            format!("the op log already holds save-push {} for {refname}, {state}; nothing was pushed", record.op_id)
        }
    };
    Checkpoint::Failed { reason }
}
