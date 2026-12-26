use std::path::PathBuf;

use verbs::context::{branch_short_name, FolderContext};
use verbs::lock::locked_two_act_waiting;
use verbs::report::Report;
use wuji_types::CheckoutRecord;

use super::{checkout_run_for, checkout_save_report, commit_save, finish_checkout_move, whole_tree_save_rule};
use crate::lock::wait_notice;
use crate::moot::note_recovered;
use crate::shell::ShellContext;
use crate::with_op_log;

const VERB: &str = "save";

pub(crate) fn run_checkout_save(
    context: &ShellContext,
    folder: &FolderContext,
    record: &CheckoutRecord,
    sentence: &str,
    named: &[PathBuf],
) -> Report {
    let run = match checkout_run_for(context, folder, record, VERB) {
        Ok(run) => run,
        Err(report) => return report,
    };
    let rule = whole_tree_save_rule(run.config.save_refuse.as_deref(), named);
    with_op_log(&run.git, &folder.common, |log| {
        note_recovered(locked_two_act_waiting(
            log,
            (&run.lock, run.own_lock.as_ref()),
            &run.key,
            context.join_wait(),
            &wait_notice,
            VERB,
            None,
            || {
                let finished = finish_checkout_move(&run, log, VERB, &[])?;
                let (saved, formatted, moved) = commit_save(&run, log, sentence, &rule, false)?;
                let branch = branch_short_name(&record.branch);
                Ok(checkout_save_report(branch, &saved, formatted.as_ref(), finished.as_ref(), moved.as_deref()))
            },
        ))
    })
    .unwrap_or_else(|report| report)
}
