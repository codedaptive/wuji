use wuji_api::OplogStore;

use wuji_types::UpdateRefsOutcome;

use super::{close_after_update, find_local_done};
use wuji_types::{Op, OplogError};
use crate::store::{append_marked_record, intent_record, read_marked_log_in, unix_seconds};

pub(crate) fn log_moveless_op(store: OplogStore<'_>, op: &Op) -> Result<(), OplogError> {
    debug_assert!(op.moves.is_empty(), "log_moveless_op logs ops with no moves");
    if find_local_done(&read_marked_log_in(store)?.records, &op.key).is_some() {
        return Ok(());
    }
    let intent = intent_record(op);
    append_marked_record(store, &intent, &[], None)?;
    let done = close_after_update(&intent, &UpdateRefsOutcome::Updated, None, unix_seconds(store));
    append_marked_record(store, &done, &[], None)
}
