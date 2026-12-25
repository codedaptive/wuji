use wuji_types::{FolderError, OpRecord, OpResult};

pub(crate) fn failed_op_refusal(record: &OpRecord) -> Option<FolderError> {
    match &record.result {
        Some(OpResult::Stale { refname, actual }) => Some(FolderError::RefMoved {
            refname: refname.clone(),
            at: actual.clone(),
        }),
        _ => None,
    }
}
