use ::join::{put_back_resolutions, restore_join_state};
use wuji_api::LogOps;
use wuji_system::System;
use wuji_types::{JoinRunError, RestoredJoin, ValuedRecord};

use super::set_index_to_branch::set_index_to_branch;
use super::{restore_failed_report, with_kept_resolutions, UndoStep};
use crate::join::{finish_pending_move, join_run_git_error, rewrite_record_to, RequestRun};
use crate::save::rewritten_base_line;
use verbs::join::snapshot_failure;
use verbs::report::{failure_report, git_folder_gone, Holder, Report};
use verbs::request_base::op_base;

const VERB: &str = "undo";

pub(super) fn folder_step<L: LogOps>(
    run: &RequestRun,
    log: &L,
    step: UndoStep,
    target: &ValuedRecord,
    undo_op: &str,
    mut earlier: Vec<String>,
) -> Result<Option<(RestoredJoin, Vec<String>)>, Report> {
    let folder = &run.folder.toplevel;
    match step {
        UndoStep::SetIndex => set_index_to_branch(run, &earlier).map(|()| None),
        UndoStep::MoveFolder => finish_pending_move(run, log, VERB, &earlier, &|error| {
            snapshot_failure(VERB, error, Holder::of(&run.target), Some(folder))
        })
        .map(|_| None),
        UndoStep::RestoreJoin => {
            let op_id = &target.record.op_id;
            match op_base(target) {
                Ok(Some((before, _))) => {
                    let line = rewritten_base_line(folder, &before.base);
                    if rewrite_record_to(run, &System, VERB, Ok(Some(before)), &earlier, None)? {
                        earlier.push(line);
                    }
                }
                Ok(None) => {}
                Err(why) => {
                    let what =
                        format!("the base op {op_id} recorded cannot be read; the paused join was not put back: {why}");
                    return Err(failure_report(VERB, &what));
                }
            }
            let not_restored = |error: JoinRunError, kept: &[String]| {
                join_run_git_error(&error)
                    .and_then(|git| git_folder_gone(VERB, git, folder, earlier.clone()))
                    .unwrap_or_else(|| {
                        let report = restore_failed_report(&error, op_id, undo_op, Holder::of(&run.target));
                        with_kept_resolutions(report, kept)
                    })
            };
            let kept = put_back_resolutions(&run.git, &System, target).map_err(|error| not_restored(error, &[]))?.kept;
            let restored =
                restore_join_state(&run.git, &System, folder, target).map_err(|error| not_restored(error, &kept))?;
            if let RestoredJoin::Restored { paused, .. } = &restored {
                earlier.push(format!("the paused join is put back: it stopped at commit {}", paused.commit));
            }
            set_index_to_branch(run, &earlier)?;
            Ok(Some((restored, kept)))
        }
    }
}
