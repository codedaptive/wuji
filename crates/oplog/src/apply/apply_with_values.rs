//! Applies one op with the caller's values: takes the log's own lock `oplog` and runs apply_held under it.
//! No unit test: it takes a real lock file and runs apply_held, which reads and appends the log file and runs git;
//! apply_held's header names the tests covering the op itself. The lock is covered by the crate's integration
//! tests (tests/oplog/oplog_lock.rs): a live `oplog` holder past the wait bound refuses the apply naming it, with
//! nothing written and no ref moved; a dead holder is taken over and the takeover logged before the op.

use std::path::Path;

use gitio::Git;

use super::apply_held::apply_held;
use super::{hold_oplog, ValuedOutcome};
use crate::store::{Op, OplogError};

/// Runs `op` against the log at `<common>/wuji/oplog.jsonl` and the refs of `git`, writing `values` (the
/// caller's name/value pairs, in the caller's order) in the intent and the closing record.
///
/// The caller runs recover first, as every command does at its start. Without it, a repeat after a kill
/// between the ref transaction and the done append would find no done record, run the transaction again
/// against refs that already moved, and log a stale failure for an op that moved.
///
/// It holds `oplog` from the repeat check through the closing record. A held `oplog` is waited for up to the
/// bound (decide_oplog_wait), then refused as OplogError::Lock naming the holder, with nothing written.
///
/// A repeat of a done key returns Repeated, with the done record's own values, before the ref names are
/// checked. A move whose ref name is empty, holds a NUL, is not a full refs/ name, or that git check-ref-format
/// refuses returns BadMove before the intent is written, so nothing is left open; a git failure while checking
/// returns OplogError::Git, also with nothing written. The rest runs through transact_and_close: one ref
/// transaction carrying the op label, then the closing record with the values, Done or Failed; its doc says how a
/// git error leaves the intent open for recover.
pub fn apply_with_values(
    git: &Git,
    common: &Path,
    op: &Op,
    values: &[(String, String)],
) -> Result<ValuedOutcome, OplogError> {
    hold_oplog(common, &op.key, || apply_held(git, common, op, values))
}
