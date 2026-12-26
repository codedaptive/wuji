use std::path::Path;

use folders::{drop_attempts_set_aside, remake_orphans};
use gitio::Git;
use verbs::config::{snapshot_settings_for, Config};
use verbs::context::context_report;
use verbs::lock::{locked_act_waiting, set_aside_lock_fault, NOTHING_SET_ASIDE};
use verbs::opkey::op_key;
use verbs::report::{failure_report, Report};
use wuji_system::System;
use wuji_types::LockName;

use crate::folder::{
    attempts_saved, dropped_report, not_removed_report, remake_stopped_report, request_folder_refusal,
    set_aside_locked, with_remade_lines,
};
use crate::lock::{folder_wait, wait_notice};
use crate::moot::note_recovered;
use crate::shell::ShellContext;
use crate::{record_for_verb, with_op_log};

const VERB: &str = "folder";

pub fn run_folder_drop(context: &ShellContext, config: &Config, cwd: &Path) -> Report {
    let folder = match crate::folder_context_at(cwd) {
        Ok(folder) => folder,
        Err(error) => return context_report(VERB, &error),
    };
    let record = match record_for_verb(VERB, &folder) {
        Ok(record) => record,
        Err(refusal) => return refusal,
    };
    if let Some(refusal) = request_folder_refusal("folder drop", record) {
        return refusal;
    }
    let Some(request) = record.request.as_deref() else {
        return failure_report(VERB, "the request folder's record names no request");
    };
    let (zone, actor) = (&record.zone, &context.actor);
    let git = Git::new(&folder.toplevel);
    let settings = snapshot_settings_for(config);
    let key = op_key(context.args.key.as_deref(), "folder-drop", &folder.toplevel, &[]);
    let lock = LockName::Join(zone.clone());
    with_op_log(&git, &folder.common, |log| {
        set_aside_locked(log, (&lock, None), &key, context.join_wait(), VERB, true, || {
            let wait = context.folders_wait;
            let remade = remake_orphans(&git, log, &System, zone, request, actor, folder_wait(wait))
                .map_err(|stopped| remake_stopped_report("drop", stopped))?;
            let saved = attempts_saved(&git, zone, request, &settings, actor)
                .map_err(|report| with_remade_lines(report, &remade))?;
            let (dropped, set_aside) = note_recovered(locked_act_waiting(
                log,
                &LockName::Folders,
                &key,
                wait,
                &wait_notice,
                VERB,
                Some(NOTHING_SET_ASIDE),
                || {
                    drop_attempts_set_aside(&git, log, &System, zone, request, &saved, actor, folder_wait(wait))
                        .map_err(|error| set_aside_lock_fault(&error).unwrap_or_else(|| not_removed_report("drop", &error)))
                },
            ))
            .map_err(|report| with_remade_lines(report, &remade))?;
            Ok((dropped_report(&dropped, &remade), set_aside))
        })
    })
}
