use ::join::{put_back_resolutions, restore_join_state};
use wuji_api::LogOps;
use wuji_system::System;
use wuji_types::{RestoredJoin, ValuedRecord};

use super::set_index_to_branch::set_index_to_branch;
use super::{restore_failed_report, with_kept_resolutions, UndoStep};
use crate::join::{finish_pending_move, rewrite_record_to, RequestRun};
use verbs::join::snapshot_failure;
use verbs::report::{failure_report, Holder, Report};
use verbs::request_base::op_base;

const VERB: &str = "undo";

pub(super) fn folder_step<L: LogOps>(
    run: &RequestRun,
    log: &L,
    step: UndoStep,
    target: &ValuedRecord,
    undo_op: &str,
) -> Result<Option<(RestoredJoin, Vec<String>)>, Report> {
    match step {
        UndoStep::SetIndex => set_index_to_branch(run).map(|()| None),
        UndoStep::MoveFolder => {
            finish_pending_move(run, log, VERB, &|error| snapshot_failure(VERB, error, Holder::of(&run.target)))
                .map(|_| None)
        }
        UndoStep::RestoreJoin => {
            let op_id = &target.record.op_id;
            let holder = Holder::of(&run.target);
            match op_base(target) {
                Ok(Some((before, _))) => rewrite_record_to(run, VERB, Ok(Some(before)), None, None)?,
                Ok(None) => {}
                Err(why) => {
                    let what =
                        format!("the base op {op_id} recorded cannot be read; the paused join was not put back: {why}");
                    return Err(failure_report(VERB, &what));
                }
            }
            let kept = put_back_resolutions(&run.git, &System, target)
                .map_err(|error| restore_failed_report(&error, op_id, undo_op, holder))?
                .kept;
            let restored = restore_join_state(&run.git, &System, &run.folder.toplevel, target)
                .map_err(|error| with_kept_resolutions(restore_failed_report(&error, op_id, undo_op, holder), &kept))?;
            set_index_to_branch(run)?;
            Ok(Some((restored, kept)))
        }
    }
}
