use verbs::join::snapshot_failure;
use verbs::report::{Holder, Report};
use wuji_api::LogOps;
use wuji_system::System;
use wuji_types::ValuedRecord;

use super::reverse_and_step::reverse_and_step;
use super::{restore_check_report, UndoStep};
use crate::join::{finish_pending_move, RequestRun};
use crate::shell::ShellContext;

const VERB: &str = "undo";

pub(super) fn take_step<L: LogOps>(
    context: &ShellContext,
    run: &RequestRun,
    log: &L,
    records: &[ValuedRecord],
    index: usize,
    step: UndoStep,
) -> Result<Report, Report> {
    if step == UndoStep::RestoreJoin {
        ::join::check_restore_join_state(&run.git, &System, &run.folder.toplevel, &records[index])
            .map_err(|error| restore_check_report(&error, Holder::of(&run.target), Some(&run.folder.toplevel)))?;
    }
    finish_pending_move(run, log, VERB, &[], &|error| {
        snapshot_failure(VERB, error, Holder::of(&run.target), Some(&run.folder.toplevel))
    })?;
    reverse_and_step(context, run, log, records, index, step)
}
