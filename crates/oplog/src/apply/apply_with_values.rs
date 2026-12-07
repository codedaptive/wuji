//! Applies one op with the caller's values: the repeat check, the ref name check, the intent, then
//! transact_and_close for the one ref transaction and the closing record; the values are written in the intent
//! and the closing record.
//! No unit test: it reads and appends the log file and runs git. find_done_in_tests, check_ref_moves_tests and
//! ref_format_verdict_tests cover its decisions. Covered by the crate's integration tests, in a throwaway
//! repository: a fresh op moves every ref and leaves an intent then a done record, both carrying the values, which
//! read_valued_log returns in order (tests/oplog/values.rs); a second apply with the same key returns Repeated with
//! the first done record and that record's values (not the second call's) and appends nothing
//! (tests/oplog/values.rs), and moves nothing (tests/oplog/apply.rs); a move with a ref name that is not a full
//! refs/ name, or is refused by git check-ref-format, is refused with OplogError::BadMove before anything is
//! written, no intent written (tests/oplog/ref_names.rs); a stale expected value moves nothing and leaves an
//! intent then a failed record naming the ref and its actual value, both carrying the values
//! (tests/oplog/values.rs). transact_and_close's header names what covers the transaction and the closing record.
//! Integration tests should cover: a move with an empty ref name or one holding a NUL is refused with
//! OplogError::BadMove before anything is written; a kill after Stale, then recover, closes an op that changes a
//! ref as failed recording each ref's actual value, and an op that changes no ref as done; the name checks do not
//! carry the op label.
use std::path::Path;

use gitio::Git;

use super::{check_ref_names, find_done_in, transact_and_close, ApplyOutcome, ValuedOutcome};
use crate::store::{append_valued_record, intent_record, read_valued_log, Op, OplogError};

/// Runs `op` against the log at `<common>/wuji/oplog.jsonl` and the refs of `git`, writing `values` (the
/// caller's name/value pairs, in the caller's order) in the intent and the closing record.
///
/// The caller runs recover first, as every command does at its start. Without it, a repeat after a kill
/// between the ref transaction and the done append would find no done record, run the transaction again
/// against refs that already moved, and log a stale failure for an op that moved.
///
/// A repeat of a done key returns Repeated, with the done record's own values, before the ref names are
/// checked. A move whose ref name is empty, holds a NUL, is not a full refs/ name, or that git check-ref-format
/// refuses returns BadMove before the intent is written, so nothing is left open; a git failure while checking
/// returns OplogError::Git, also with nothing written.
///
/// The rest runs through transact_and_close: one ref transaction carrying the op label (op_label), then the
/// closing record with the values, Done or Failed; its doc says how a git error leaves the intent open for
/// recover. The name check runs unlabelled.
pub fn apply_with_values(
    git: &Git,
    common: &Path,
    op: &Op,
    values: &[(String, String)],
) -> Result<ValuedOutcome, OplogError> {
    if let Some(done) = find_done_in(&read_valued_log(common)?.records, &op.key, |v| &v.record) {
        return Ok(ValuedOutcome {
            outcome: ApplyOutcome::Repeated(done.record.clone()),
            values: done.values.clone(),
        });
    }
    check_ref_names(git, &op.moves)?;
    let intent = intent_record(op);
    append_valued_record(common, &intent, values)?;
    Ok(ValuedOutcome {
        outcome: transact_and_close(git, common, op, &intent, values)?,
        values: values.to_vec(),
    })
}
