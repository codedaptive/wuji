//! What a Failed op's record says the refusal was: a ref that had moved, or the op's step refusing.

use wuji_types::{OpRecord, OpResult};

use super::FolderError;

/// Some(RefMoved) naming the stale ref and what it held (None: absent) when `record`'s result is Stale;
/// Some(StepRefused) with the step's why when it is StepRefused; None for any other result, or none.
pub(crate) fn failed_op_refusal(record: &OpRecord) -> Option<FolderError> {
    match &record.result {
        Some(OpResult::Stale { refname, actual }) => Some(FolderError::RefMoved {
            refname: refname.clone(),
            at: actual.clone(),
        }),
        Some(OpResult::StepRefused { why }) => Some(FolderError::StepRefused { why: why.clone() }),
        Some(OpResult::Moved | OpResult::NotMoved { .. }) => None,
        None => None,
    }
}
