//! Applies one op with the caller's values as apply_protected_with_values does, with the caller's step run after
//! the intent is appended and before the ref transaction; the values are written in the intent, the done or failed
//! record and the step-refused record. The whole of it, step included, runs under the log's own lock `oplog`.
//! No unit test: it takes a real lock file, reads and appends the log file and runs git; find_done_in_tests,
//! check_ref_moves_tests, ref_format_verdict_tests and protected_move_verdict_tests cover its decisions. Covered by
//! the crate's integration tests: tests/oplog/oplog_lock.rs, a recover waits while another process's step runs
//! and leaves this op's intent for it to close; tests/oplog/protected_step.rs, in a throwaway repository: the
//! step runs with the intent alone in the log, carrying the values, and no ref moved, then the refs move and a
//! done record with the values closes the intent; a step that refuses with StepRefused closes the intent failed as
//! step-refused with its why as the record's why and the values, moves no ref, and the caller gets that StepRefused
//! back; a done key returns Repeated with the done record's own values (not the caller's), runs no step and writes
//! nothing; a bad ref name (BadMove) or a refused protected move (Protected) returns before the intent and the
//! step, with nothing written; a step that panics leaves the intent open, recover closes it failed not-moved, and a
//! repeat runs the step again and applies Done.
//! Integration tests should cover: a failed step whose closing append also fails returns the step's error with
//! the intent left open.

use std::path::Path;

use gitio::Git;

use super::{check_protected_moves, ProtectedRef};
use crate::apply::{
    check_ref_moves, check_ref_names, find_done_in, hold_oplog, transact_and_close, ApplyOutcome, ValuedOutcome,
};
use crate::store::{
    append_marked_record, close_record, intent_record, read_valued_log, unix_now, Op, OpPhase, OpResult, OplogError,
};

/// Runs `op` as apply_protected_with_values runs it, writing `values` in the intent, the done or failed record and
/// the step-refused record, with `step` run once the intent is in the log and before the ref transaction, so work
/// the step does on disk is logged before it starts.
///
/// It holds `oplog` from the repeat check through the closing record, step included, so the step runs while
/// `oplog` is held: it must not write the log or take a lock. A held `oplog` is waited for up to the bound, then
/// refused as OplogError::Lock with nothing written and no step run.
///
/// The caller runs recover first, as for apply. A repeat of a done key returns Repeated, with the done record's own
/// values (not the caller's), and runs no step. Then check_ref_moves and check_ref_names refuse a bad ref name as
/// BadMove, and a refused protected move returns Protected; all come before the intent, so nothing is written and
/// the step does not run.
///
/// A step that fails closes the intent `failed` with `{outcome: step-refused, why: <the error's Display>}` and the
/// values, moves no ref, and returns the step's error. A step gives its own refusal as OplogError::StepRefused,
/// whose why is recorded as given; Git and Io carry its git and file failures. When appending that failed record
/// itself fails, the step's error is still the one returned (as with_lock returns the work's error over the
/// release's); the intent stays open and recover closes it failed not-moved. A step that succeeds is followed by
/// transact_and_close: one transaction carrying the op label, then the closing record with the values, Done or
/// Failed.
///
/// The step must be safe to repeat: an intent left open by a kill or panic during the step is closed by recover
/// as failed not-moved, and the caller's repeat of the op runs the step again.
pub fn apply_protected_with_step(
    git: &Git,
    common: &Path,
    op: &Op,
    protected: &[ProtectedRef],
    values: &[(String, String)],
    step: impl FnOnce() -> Result<(), OplogError>,
) -> Result<ValuedOutcome, OplogError> {
    hold_oplog(common, &op.key, || {
        if let Some(done) = find_done_in(&read_valued_log(common)?.records, &op.key, |v| &v.record) {
            return Ok(ValuedOutcome {
                outcome: ApplyOutcome::Repeated(done.record.clone()),
                values: done.values.clone(),
            });
        }
        check_ref_moves(&op.moves)?;
        check_protected_moves(git, &op.moves, protected)?;
        check_ref_names(git, &op.moves)?;
        let intent = intent_record(op);
        append_marked_record(common, &intent, values, None)?;
        if let Err(e) = step() {
            let why = OpResult::StepRefused { why: e.to_string() };
            let closed = close_record(&intent, OpPhase::Failed, why, unix_now());
            // The step's error wins over a failure to log its closing record; recover closes the open intent.
            let _ = append_marked_record(common, &closed, values, None);
            return Err(e);
        }
        Ok(ValuedOutcome {
            outcome: transact_and_close(git, common, op, &intent, values)?,
            values: values.to_vec(),
        })
    })
}
