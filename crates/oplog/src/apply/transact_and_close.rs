use wuji_api::{read_ref_value, OplogStore};

use wuji_types::{UpdateRefsOutcome};

use wuji_types::{op_label, ApplyOutcome, Op, OpRecord, OplogError};
use super::{close_after_update, ref_updates};
use crate::store::{append_marked_record, unix_seconds};

pub(crate) fn transact_and_close<G: ?Sized + wuji_api::GitRefs>(
    git: &G,
    store: OplogStore<'_>,
    op: &Op,
    intent: &OpRecord,
    values: &[(String, String)],
) -> Result<ApplyOutcome, OplogError> {
    let outcome = git
        .update_refs_labelled(&ref_updates(&op.moves), Some(&op_label(&op.op_id)))
        .map_err(OplogError::Git)?;
    let actual = match &outcome {
        UpdateRefsOutcome::Updated => None,
        UpdateRefsOutcome::Stale { refname } => read_ref_value(git, refname)?,
    };
    let closed = close_after_update(intent, &outcome, actual, unix_seconds(store));
    append_marked_record(store, &closed, values, None)?;
    Ok(match outcome {
        UpdateRefsOutcome::Updated => ApplyOutcome::Done(closed),
        UpdateRefsOutcome::Stale { .. } => ApplyOutcome::Failed(closed),
    })
}
