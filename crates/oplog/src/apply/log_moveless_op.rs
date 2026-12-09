//! Logs an op that moves no ref (a lock-takeover or a takeover-guard-removal) under an `oplog` lock its caller
//! holds: its intent, then its done record, with no git run. Its callers are hold_oplog, which has no Git, and
//! with_lock_waiting.
//! No unit test: it reads and appends the log file. Covered by the crate's integration tests, in a throwaway
//! repository: a dead `oplog` holder's takeover is logged as an intent then a done record before the writer's op
//! (tests/oplog/oplog_lock.rs); a stale lock's takeover is logged before with_lock's work (tests/oplog/with_lock.rs);
//! each removed takeover guard is logged as one op that closes done (tests/oplog/takeover_guards.rs).

use std::path::Path;

use gitio::UpdateRefsOutcome;

use super::{close_after_update, find_done_in};
use crate::store::{append_marked_record, intent_record, read_valued_log, unix_now, Op, OplogError};

/// Appends `op`'s intent, then the done record an applied transaction would close it with, both with no values.
/// A key the log already has a done record for writes nothing, as apply's repeat check does. The caller holds
/// `oplog`; this takes no lock.
pub(crate) fn log_moveless_op(common: &Path, op: &Op) -> Result<(), OplogError> {
    debug_assert!(op.moves.is_empty(), "log_moveless_op logs ops with no moves");
    if find_done_in(&read_valued_log(common)?.records, &op.key, |v| &v.record).is_some() {
        return Ok(());
    }
    let intent = intent_record(op);
    append_marked_record(common, &intent, &[], None)?;
    let done = close_after_update(&intent, &UpdateRefsOutcome::Updated, None, unix_now());
    append_marked_record(common, &done, &[], None)
}
