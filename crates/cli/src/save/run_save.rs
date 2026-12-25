use verbs::lock::locked_act_waiting;
use verbs::report::Report;
use verbs::context::FolderContext;
use wuji_types::{FolderKind, ListedRecord};

use super::{run_checkout_save, save_local, save_report, save_rule_for, save_run_for, save_sentence};
use crate::lock::wait_notice;
use crate::moot::note_recovered;
use crate::shell::ShellContext;
use crate::status::next_as_status;
use crate::{record_for_verb, with_op_log};

pub fn run_save(context: &ShellContext) -> Report {
    let (sentence, named) = match save_sentence(&context.args.rest, context.args.json) {
        Ok(read) => read,
        Err(report) => return report,
    };
    if let Some(folder @ FolderContext { record: ListedRecord::Checkout(record), .. }) = &context.folder {
        return run_checkout_save(context, folder, record, sentence, &named);
    }
    let read = save_run_for(context, "save").and_then(|run| Ok((record_for_verb("save", run.folder)?, run)));
    let (record, run) = match read {
        Ok(read) => read,
        Err(report) => return report,
    };
    let rule = save_rule_for(record, run.config.save_refuse.as_deref(), &named);
    with_op_log(&run.git, &run.folder.common, |log| {
        note_recovered(locked_act_waiting(log, &run.lock, &run.key, context.join_wait(), &wait_notice, "save", None, || {
            let local = save_local(&run, log, sentence, &rule)?;
            let attempt_next =
                matches!(record.kind, FolderKind::Attempt(_)).then(|| next_as_status(context, &run, "save"));
            Ok(save_report(
                &local.saved,
                local.formatted.as_ref(),
                local.finished.as_ref(),
                local.moved.as_deref(),
                attempt_next.as_deref(),
            ))
        }))
    })
    .unwrap_or_else(|report| report)
}
