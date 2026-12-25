use wuji_api::OplogStore;

use wuji_types::UpdateRefsOutcome;

use super::close_after_update;
use wuji_types::{find_done_in, Op, OplogError};
use crate::store::{append_marked_record, intent_record, read_valued_log_in, unix_seconds};

pub(crate) fn log_moveless_op(store: OplogStore<'_>, op: &Op) -> Result<(), OplogError> {
    debug_assert!(op.moves.is_empty(), "log_moveless_op logs ops with no moves");
    if find_done_in(&read_valued_log_in(store)?.records, &op.key, |v| &v.record).is_some() {
        return Ok(());
    }
    let intent = intent_record(op);
    append_marked_record(store, &intent, &[], None)?;
    let done = close_after_update(&intent, &UpdateRefsOutcome::Updated, None, unix_seconds(store));
    append_marked_record(store, &done, &[], None)
}
