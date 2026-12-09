//! The part of an apply after its intent is in the log: one ref transaction carrying the op label, then the
//! closing record, with the caller's values written in it. It runs under the `oplog` lock its caller holds and
//! takes no lock.
//! No unit test: it runs git and appends the log file. ref_updates_tests and close_after_update_tests cover its
//! decisions. Covered by the crate's integration tests, in a throwaway repository, through apply_with_values and
//! apply_protected_with_step: a fresh op moves every ref and leaves a done record carrying the values
//! (tests/oplog/values.rs); a stale expected value moves nothing and leaves a failed record naming the ref and its
//! actual value (tests/oplog/values.rs); an op with no moves, applied, closes done
//! (tests/oplog/takeover_guards.rs); an all-zero new deletes the ref (tests/oplog/undo_restore.rs); a
//! reference-transaction hook sees the op label, WUJI_OP=<op_id>, on the transaction (tests/oplog/attribution.rs);
//! after a step that succeeds, the transaction moves the refs and closes done (tests/oplog/protected_step.rs).
//! Integration tests should cover: a stale refusal of an absent ref records its actual value as null; a git
//! failure in the transaction returns OplogError::Git with the intent left open; an error reading the refused ref
//! after a stale refusal returns that error with the intent open; the stale read does not carry the op label.

use std::path::Path;

use gitio::{Git, UpdateRefsOutcome};

use super::{close_after_update, op_label, ref_updates, ApplyOutcome};
use crate::store::{append_marked_record, read_ref_value, unix_now, Op, OpRecord, OplogError};

/// Runs `op`'s moves as one transaction and appends the record closing `intent` (already in the log at
/// `<common>/wuji/oplog.jsonl`), writing `values` in it: Done when the transaction applied, Failed naming the
/// refused ref and its actual value when an expected old value was stale.
///
/// The transaction runs through update_refs_labelled with the op label, WUJI_OP=<op.op_id> (op_label), so the
/// guard hook can match it to the open intent; the read after a stale refusal runs unlabelled.
///
/// The transaction runs even with no moves: git accepts an empty one. The crate's own lock-takeover and
/// takeover-guard-removal ops do not come here: log_moveless_op logs them with no git run.
///
/// A git error in the transaction returns with the intent open, and recover settles it from the refs: done if
/// every ref the op changes is at new (so done when it changes none), failed if it changes at least one ref and
/// none of them is at new. An error reading the refused ref after Stale also returns with the intent open;
/// recover then closes it as done when the op changes no ref; otherwise as failed, recording each ref's actual
/// value, unless a ref the op changes already holds its new value: then done when every ref the op changes is
/// at new, and refused as Mixed otherwise.
pub(crate) fn transact_and_close(
    git: &Git,
    common: &Path,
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
    let closed = close_after_update(intent, &outcome, actual, unix_now());
    append_marked_record(common, &closed, values, None)?;
    Ok(match outcome {
        UpdateRefsOutcome::Updated => ApplyOutcome::Done(closed),
        UpdateRefsOutcome::Stale { .. } => ApplyOutcome::Failed(closed),
    })
}
