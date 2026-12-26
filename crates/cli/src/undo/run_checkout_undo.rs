use verbs::context::{branch_short_name, FolderContext};
use verbs::lock::locked_two_act_waiting;
use verbs::report::{failure_report, Holder, Report};
use wuji_api::{GitRefs, LogOps};
use wuji_types::{snapshot_ref_name, CheckoutRecord};

use super::already_undone::already_undone;
use super::take_step::take_step;
use super::{
    checkout_joined_refusal, choose_undo, nothing_to_undo_report, undo_error_report, undo_refusal, UndoChoice,
};
use crate::join::{checkout_join_run, RequestRun};
use crate::lock::wait_notice;
use crate::moot::note_recovered;
use crate::shell::ShellContext;
use crate::with_op_log;

const VERB: &str = "undo";

pub(crate) fn run_checkout_undo(context: &ShellContext, folder: &FolderContext, record: &CheckoutRecord) -> Report {
    let run = match checkout_join_run(context, folder, record, VERB) {
        Ok(run) => run,
        Err(report) => return report,
    };
    let snapshot_ref = match snapshot_ref_name(&run.target) {
        Ok(name) => name,
        Err(error) => return failure_report(VERB, &error.to_string()),
    };
    match run.git.check_ref_format(&snapshot_ref) {
        Ok(true) => {}
        Ok(false) => return failure_report(VERB, &format!("{snapshot_ref} is not a valid ref name")),
        Err(error) => return failure_report(VERB, &error.to_string()),
    }
    let undone = with_op_log(&run.git, &folder.common, |log| {
        note_recovered(locked_two_act_waiting(
            log,
            (&run.lock, run.own_lock.as_ref()),
            &run.key,
            context.join_wait(),
            &wait_notice,
            VERB,
            None,
            || act(context, &run, log, record, snapshot_ref),
        ))
    });
    undone.unwrap_or_else(|report| report)
}

fn act<L: LogOps>(
    context: &ShellContext,
    run: &RequestRun,
    log: &L,
    record: &CheckoutRecord,
    snapshot_ref: String,
) -> Result<Report, Report> {
    let own = [record.branch.clone(), snapshot_ref];
    let records = crate::read_local_valued_log(&run.folder.common)
        .map_err(|error| undo_error_report(&error, Holder::Checkout))?;
    let choice = choose_undo(&records, &context.actor, &own, &record.parent);
    match choice {
        UndoChoice::Nothing => Ok(nothing_to_undo_report("ccwuji status")),
        UndoChoice::ZoneOwns { op_id } => Ok(checkout_joined_refusal(branch_short_name(&record.parent), &op_id)),
        UndoChoice::Resolved { .. } | UndoChoice::NotAStep { .. } => {
            undo_refusal(&choice, Holder::Checkout)
                .ok_or_else(|| failure_report(VERB, "a refused choice gave no refusal"))
        }
        UndoChoice::Step { index, step } => take_step(context, run, log, &records, index, step),
        UndoChoice::AlreadyUndone { undo_op, reversed_op, step } => {
            already_undone(run, log, &records, &undo_op, &reversed_op, step)
        }
    }
}
