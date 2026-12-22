use oplog::{read_valued_log, KillPidProbe, ValuedRecord};

use super::folder_step::folder_step;
use super::reverse_and_step::reverse_and_step;
use super::set_index_to_branch::set_index_to_branch;
use super::{
    already_undone_report, choice_refusal, choose_undo, nothing_to_undo_report, own_refs, restore_check_report,
    undo_error_report, with_kept_resolutions, with_restored, UndoChoice, UndoStep,
};
use crate::args::no_arguments_report;
use crate::join::{finish_pending_move, snapshot_failure, RequestRun};
use crate::lock::locked_act_waiting;
use crate::report::{failure_report, Report};
use crate::save::save_run_for;
use crate::shell::ShellContext;
use crate::status::next_as_status;
use crate::undo_reason::done_record;
use crate::zone_pause::find_paused_zone;

const VERB: &str = "undo";

pub fn run_undo(context: &ShellContext) -> Report {
    let args = &context.args;
    if let Some(usage) = no_arguments_report(VERB, &args.rest, args.json) {
        return usage;
    }
    let run = match save_run_for(context, VERB) {
        Ok(run) => run,
        Err(report) => return report,
    };
    let Some(own) = own_refs(&run.folder.record) else {
        return failure_report(VERB, "this folder's record names no branch of its own; actor_for refuses a zone folder");
    };
    locked_act_waiting(&run.git, &run.folder.common, &run.lock, &run.key, context.join_wait(), &KillPidProbe, VERB, None, || {
        let records = read_valued_log(&run.folder.common).map_err(|error| undo_error_report(&error))?.records;
        let choice = choose_undo(&records, &context.actor, &own, &format!("refs/heads/zone/{}", run.target.zone));
        match choice {
            UndoChoice::Nothing => Ok(nothing_to_undo_report(&next_as_status(context, &run, VERB))),
            UndoChoice::ZoneOwns { .. } | UndoChoice::Resolved { .. } | UndoChoice::NotAStep { .. } => {
                let paused = match choice {
                    UndoChoice::ZoneOwns { .. } => {
                        find_paused_zone(&run.git, &run.target.zone).map_err(|why| failure_report(VERB, &why))?
                    }
                    _ => None,
                };
                choice_refusal(&choice, &run.target.zone, paused.as_ref().map(|paused| paused.folder.as_path()))
                    .ok_or_else(|| failure_report(VERB, "a refused choice gave no refusal"))
            }
            UndoChoice::Step { index, step } => {
                if step == UndoStep::RestoreJoin {
                    ::join::check_restore_join_state(&run.git, &run.folder.toplevel, &records[index])
                        .map_err(|error| restore_check_report(&error))?;
                }
                finish_pending_move(&run, VERB, &|error| snapshot_failure(VERB, error))?;
                reverse_and_step(context, &run, &records, index, step)
            }
            UndoChoice::AlreadyUndone { undo_op, reversed_op, step } => {
                already_undone(&run, &records, &undo_op, &reversed_op, step)
            }
        }
    })
    .unwrap_or_else(|report| report)
}

/// The pending move finished, then the folder step made again: SetIndex re-sets the index to the branch's tree;
/// MoveFolder needs nothing more; RestoreJoin reads the reversed op's Done record and runs folder_step, which puts
/// the folder record, the remembered resolutions and the paused join back and then sets the index (a record missing
/// from the log is failure_report). The report is already_undone_report; when a restore ran, with_restored, then
/// with_kept_resolutions naming each key changed since and kept.
fn already_undone(
    run: &RequestRun,
    records: &[ValuedRecord],
    undo_op: &str,
    reversed_op: &str,
    step: UndoStep,
) -> Result<Report, Report> {
    finish_pending_move(run, VERB, &|error| snapshot_failure(VERB, error))?;
    let restored = match step {
        UndoStep::SetIndex => set_index_to_branch(run).map(|()| None)?,
        UndoStep::MoveFolder => None,
        UndoStep::RestoreJoin => {
            let Some(target) = done_record(records, reversed_op) else {
                let why = format!(
                    "op {reversed_op}, which undo op {undo_op} reversed, is not in the op log, so the paused join \
                     cannot be read"
                );
                return Err(failure_report(VERB, &why));
            };
            folder_step(run, step, target, undo_op)?
        }
    };
    let report = already_undone_report(undo_op, reversed_op, step);
    Ok(restored.iter().fold(report, |report, (join, kept)| with_kept_resolutions(with_restored(report, join), kept)))
}
