use verbs::join::snapshot_failure;
use verbs::report::{failure_report, Holder, Report};
use verbs::undo_reason::done_record;
use wuji_api::LogOps;
use wuji_types::ValuedRecord;

use super::folder_step::folder_step;
use super::set_index_to_branch::set_index_to_branch;
use super::{already_undone_report, with_kept_resolutions, with_restored, UndoStep};
use crate::join::{finish_pending_move, RequestRun};

const VERB: &str = "undo";

pub(super) fn already_undone<L: LogOps>(
    run: &RequestRun,
    log: &L,
    records: &[ValuedRecord],
    undo_op: &str,
    reversed_op: &str,
    step: UndoStep,
) -> Result<Report, Report> {
    finish_pending_move(run, log, VERB, &[], &|error| {
        snapshot_failure(VERB, error, Holder::of(&run.target), Some(&run.folder.toplevel))
    })?;
    let restored = match step {
        UndoStep::SetIndex => set_index_to_branch(run, &[]).map(|()| None)?,
        UndoStep::MoveFolder => None,
        UndoStep::RestoreJoin => {
            let Some(target) = done_record(records, reversed_op) else {
                let why = format!(
                    "op {reversed_op}, which undo op {undo_op} reversed, is not in the op log, so the paused join \
                     cannot be read"
                );
                return Err(failure_report(VERB, &why));
            };
            folder_step(run, log, step, target, undo_op, Vec::new())?
        }
    };
    let report = already_undone_report(undo_op, reversed_op, step);
    Ok(restored.iter().fold(report, |report, (join, kept)| with_kept_resolutions(with_restored(report, join), kept)))
}
