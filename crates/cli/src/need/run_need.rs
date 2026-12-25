use wuji_system::System;
use folders::need_waiting;
use gitio::Git;
use verbs::args::{usage_report, UsageError};
use verbs::config::snapshot_settings_for;
use verbs::context::FolderContext;
use verbs::lock::{lock_name_for, locked_act_waiting};
use verbs::opkey::op_key;
use verbs::report::{failure_report, Report};
use wuji_types::gaps;

use super::{need_error_report, need_report, need_with_next, read_need_paths};
use crate::join::attempt_refusal;
use crate::lock::{folder_wait, wait_notice};
use crate::moot::note_recovered;
use crate::shell::ShellContext;
use crate::status::{read_branch_tips, read_progress};
use crate::with_op_log;

pub fn run_need(context: &ShellContext) -> Report {
    act(context).unwrap_or_else(|report| report)
}

fn act(context: &ShellContext) -> Result<Report, Report> {
    let args = &context.args;
    if args.rest.is_empty() {
        let reason = "need takes one or more paths".to_string();
        return Err(usage_report(&UsageError { verb: Some("need".to_string()), reason, json: args.json }));
    }
    if let Some(refusal) = context.folder.as_ref().and_then(|folder| attempt_refusal("need", &folder.record)) {
        return Err(refusal);
    }
    let (Some(folder), Some(config)) = (&context.folder, &context.config) else {
        let what = "need runs with its folder and the Wuji config, and the shell gave it neither";
        return Err(failure_report("need", what));
    };
    let git = Git::new(&folder.toplevel);
    let clean = read_need_paths(&git, &folder.toplevel, &args.rest)?;
    let Some(request) = folder.record.request.as_deref() else {
        return Err(failure_report("need", "this folder's record names no request"));
    };
    read_branch_tips(&git, &folder.record.zone, request, "need")?;
    let Some(lock) = lock_name_for(args.verb.lock, &folder.record.zone) else {
        return Err(failure_report("need", "the verb table gives need no lock; need runs under join-<zone>"));
    };
    with_op_log(&git, &folder.common, |log| {
        let needed = note_recovered(locked_act_waiting(
            log,
            &lock,
            &op_key(args.key.as_deref(), "need", &folder.toplevel, &[]),
            context.join_wait(),
            &wait_notice,
            "need",
            None,
            || {
                need_waiting(&git, log, &System, &folder.toplevel, &clean, &context.actor, folder_wait(context.folders_wait))
                    .map_err(|error| need_error_report(&error))
            },
        ))?;
        let report = need_report(&clean, &needed.added, &gaps(&needed.record), String::new());
        let progress = read_progress(
            &FolderContext { record: needed.record, ..folder.clone() },
            &snapshot_settings_for(config),
            &context.actor,
            "need",
        );
        Ok(need_with_next(report, progress.map(|(state, _)| state)))
    })
}
