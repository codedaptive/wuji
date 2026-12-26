use folders::Folders;
use verbs::context::FolderContext;
use verbs::lock::locked_act_waiting;
use verbs::report::{failure_report, Holder, Report};
use verbs::zone_pause::find_paused_zone;
use wuji_system::System;
use wuji_types::ListedRecord;

use super::already_undone::already_undone;
use super::take_step::take_step;
use super::{
    choice_refusal, choose_undo, nothing_to_undo_report, own_refs, run_checkout_undo, undo_error_report, UndoChoice,
};
use crate::args::no_arguments_report;
use crate::lock::wait_notice;
use crate::moot::note_recovered;
use crate::save::{request_of_target, save_run_for};
use crate::shell::ShellContext;
use crate::status::next_as_status;
use crate::{record_for_verb, with_op_log};

const VERB: &str = "undo";

pub fn run_undo(context: &ShellContext) -> Report {
    if let Some(folder @ FolderContext { record: ListedRecord::Checkout(record), .. }) = &context.folder {
        return run_checkout_undo(context, folder, record);
    }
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
            let (zone, ..) = request_of_target(&run.target, &run.folder.toplevel, VERB)?;
            let records = crate::read_local_valued_log(&run.folder.common)
                .map_err(|error| undo_error_report(&error, Holder::Request))?;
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
                    let paused_folder = paused.as_ref().map(|paused| paused.folder.as_path());
                    choice_refusal(&choice, zone, paused_folder, Holder::Request)
                        .ok_or_else(|| failure_report(VERB, "a refused choice gave no refusal"))
                }
                UndoChoice::Step { index, step } => take_step(context, &run, log, &records, index, step),
                UndoChoice::AlreadyUndone { undo_op, reversed_op, step } => {
                    already_undone(&run, log, &records, &undo_op, &reversed_op, step)
                }
            }
        }))
    })
    .unwrap_or_else(|report| report)
}
