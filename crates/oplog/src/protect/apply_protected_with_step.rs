//! Applies one op as apply_protected does, with the caller's step run after the intent is appended and before
//! the ref transaction.
//! No unit test: it reads and appends the log file and runs git; find_done_record_tests, check_ref_moves_tests,
//! ref_format_verdict_tests and protected_move_verdict_tests cover its decisions. Covered by the crate's
//! integration tests (tests/oplog/protected_step.rs), in a throwaway repository: the step runs with the intent
//! alone in the log and no ref moved, then the refs move and a done record closes the intent; a step that fails
//! closes the intent failed as step-refused with the error's text, moves no ref and returns its error; a done key
//! returns Repeated, runs no step and writes nothing; a bad ref name (BadMove) or a refused protected move
//! (Protected) returns before the intent and the step, with nothing written; a step that panics leaves the intent
//! open, recover closes it failed not-moved, and a repeat runs the step again and applies Done.
//! Integration tests should cover: a failed step whose closing append also fails returns the step's error with
//! the intent left open.

use std::path::Path;

use gitio::Git;

use super::{check_protected_moves, ProtectedRef};
use crate::apply::{check_ref_moves, check_ref_names, find_done_record, transact_and_close, ApplyOutcome};
use crate::store::{
    append_op_record, close_record, intent_record, read_op_log, unix_now, Op, OpPhase, OpResult, OplogError,
};

/// Runs `op` as apply_protected runs it, with `step` run once the intent is in the log and before the ref
/// transaction, so work the step does on disk is logged before it starts.
///
/// The caller runs recover first, as for apply. A repeat of a done key returns Repeated and runs no step. Then
/// check_ref_moves and check_ref_names refuse a bad ref name as BadMove, and a refused protected move returns
/// Protected; all come before the intent, so nothing is written and the step does not run.
///
/// A step that fails closes the intent `failed` with `{outcome: step-refused, why: <the error's Display>}`,
/// moves no ref, and returns the step's error. When appending that failed record itself fails, the step's error
/// is still the one returned (as with_lock returns the work's error over the release's); the intent stays open
/// and recover closes it failed not-moved. A step that succeeds is followed by transact_and_close: one
/// transaction carrying the op label, then the closing record, Done or Failed.
///
/// The step must be safe to repeat: an intent left open by a kill or panic during the step is closed by recover
/// as failed not-moved, and the caller's repeat of the op runs the step again.
pub fn apply_protected_with_step(
    git: &Git,
    common: &Path,
    op: &Op,
    protected: &[ProtectedRef],
    step: impl FnOnce() -> Result<(), OplogError>,
) -> Result<ApplyOutcome, OplogError> {
    if let Some(done) = find_done_record(&read_op_log(common)?.records, &op.key) {
        return Ok(ApplyOutcome::Repeated(done.clone()));
    }
    check_ref_moves(&op.moves)?;
    check_protected_moves(git, &op.moves, protected)?;
    check_ref_names(git, &op.moves)?;
    let intent = intent_record(op);
    append_op_record(common, &intent)?;
    if let Err(e) = step() {
        let closed = close_record(&intent, OpPhase::Failed, OpResult::StepRefused { why: e.to_string() }, unix_now());
        // The step's error wins over a failure to log its closing record; recover closes the open intent.
        let _ = append_op_record(common, &closed);
        return Err(e);
    }
    transact_and_close(git, common, op, &intent, &[])
}
