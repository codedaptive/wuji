use folders::Folders;
use verbs::join::snapshot_failure;
use verbs::lock::locked_act_waiting;
use verbs::report::{failure_report, Report};
use verbs::undo_reason::done_record;
use verbs::zone_pause::find_paused_zone;
use wuji_api::LogOps;
use wuji_system::System;
use wuji_types::ValuedRecord;

use super::folder_step::folder_step;
use super::reverse_and_step::reverse_and_step;
use super::set_index_to_branch::set_index_to_branch;
use super::{
    already_undone_report, choice_refusal, choose_undo, nothing_to_undo_report, own_refs, restore_check_report,
    undo_error_report, with_kept_resolutions, with_restored, UndoChoice, UndoStep,
};
use crate::args::no_arguments_report;
use crate::join::{finish_pending_move, RequestRun};
use crate::lock::wait_notice;
use crate::moot::note_recovered;
use crate::save::{request_of_target, save_run_for};
use crate::shell::ShellContext;
use crate::status::next_as_status;
use crate::{record_for_verb, with_op_log};

const VERB: &str = "undo";

pub fn run_undo(context: &ShellContext) -> Report {
    let args = &context.args;
    if let Some(usage) = no_arguments_report(VERB, &args.rest, args.json) {
        return usage;
    }
    let read = save_run_for(context, VERB).and_then(|run| Ok((record_for_verb(VERB, run.folder)?, run)));
    let (record, run) = match read {
        Ok(read) => read,
        Err(report) => return report,
    };
    let Some(own) = own_refs(record) else {
        return failure_report(VERB, "this folder's record names no branch of its own; actor_for refuses a zone folder");
    };
    with_op_log(&run.git, &run.folder.common, |log| {
        note_recovered(locked_act_waiting(log, &run.lock, &run.key, context.join_wait(), &wait_notice, VERB, None, || {
            let (zone, ..) = request_of_target(&run.target, VERB)?;
            let records = crate::read_local_valued_log(&run.folder.common).map_err(|error| undo_error_report(&error))?;
            let choice = choose_undo(&records, &context.actor, &own, &format!("refs/heads/zone/{zone}"));
            match choice {
                UndoChoice::Nothing => Ok(nothing_to_undo_report(&next_as_status(context, &run, VERB))),
                UndoChoice::ZoneOwns { .. } | UndoChoice::Resolved { .. } | UndoChoice::NotAStep { .. } => {
                    let paused = match choice {
                        UndoChoice::ZoneOwns { .. } => {
                            let folders = Folders::new(&run.git, log, &System);
                            find_paused_zone(&run.git, &folders, &System, zone)
                                .map_err(|why| failure_report(VERB, &why))?
                        }
                        _ => None,
                    };
                    choice_refusal(&choice, zone, paused.as_ref().map(|paused| paused.folder.as_path()))
                        .ok_or_else(|| failure_report(VERB, "a refused choice gave no refusal"))
                }
                UndoChoice::Step { index, step } => {
                    if step == UndoStep::RestoreJoin {
                        ::join::check_restore_join_state(&run.git, &System, &run.folder.toplevel, &records[index])
                            .map_err(|error| restore_check_report(&error))?;
                    }
                    finish_pending_move(&run, log, VERB, &|error| snapshot_failure(VERB, error))?;
                    reverse_and_step(context, &run, log, &records, index, step)
                }
                UndoChoice::AlreadyUndone { undo_op, reversed_op, step } => {
                    already_undone(&run, log, &records, &undo_op, &reversed_op, step)
                }
            }
        }))
    })
    .unwrap_or_else(|report| report)
}

fn already_undone<L: LogOps>(
    run: &RequestRun,
    log: &L,
    records: &[ValuedRecord],
    undo_op: &str,
    reversed_op: &str,
    step: UndoStep,
) -> Result<Report, Report> {
    finish_pending_move(run, log, VERB, &|error| snapshot_failure(VERB, error))?;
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
            folder_step(run, log, step, target, undo_op)?
        }
    };
    let report = already_undone_report(undo_op, reversed_op, step);
    Ok(restored.iter().fold(report, |report, (join, kept)| with_kept_resolutions(with_restored(report, join), kept)))
}
