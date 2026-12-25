use std::path::Path;

use folders::{drop_attempts_set_aside, remake_orphans};
use gitio::Git;
use oplog::KillPidProbe;
use wuji_system::System;
use wuji_types::LockName;

use super::{
    attempts_saved, dropped_report, not_removed_report, remake_stopped_report, request_folder_refusal,
    set_aside_locked, with_remade_lines,
};
use crate::config::{snapshot_settings_for, Config};
use crate::context::{context_report, read_folder_context};
use crate::lock::{folder_wait, locked_act_waiting, set_aside_lock_fault, NOTHING_SET_ASIDE};
use crate::opkey::op_key;
use crate::report::{failure_report, Report};
use crate::shell::ShellContext;
use crate::with_op_log;

const VERB: &str = "folder";

pub fn run_folder_drop(context: &ShellContext, config: &Config, cwd: &Path) -> Report {
    let folder = match read_folder_context(cwd) {
        Ok(folder) => folder,
        Err(error) => return context_report(VERB, &error),
    };
    if let Some(refusal) = request_folder_refusal("folder drop", &folder.record) {
        return refusal;
    }
    let Some(request) = folder.record.request.as_deref() else {
        return failure_report(VERB, "the request folder's record names no request");
    };
    let (zone, actor) = (&folder.record.zone, &context.actor);
    let git = Git::new(&folder.toplevel);
    let settings = snapshot_settings_for(config);
    let key = op_key(context.args.key.as_deref(), "folder-drop", &folder.toplevel, &[]);
    let lock = LockName::Join(zone.clone());
    set_aside_locked(&git, &folder.common, &lock, &key, context.join_wait(), VERB, true, || {
        let wait = context.folders_wait;
        with_op_log(&git, &folder.common, |log| {
            let remade = remake_orphans(&git, log, &System, zone, request, actor, folder_wait(wait))
                .map_err(|stopped| remake_stopped_report("drop", stopped))?;
            let saved = attempts_saved(&git, zone, request, &settings, actor)
                .map_err(|report| with_remade_lines(report, &remade))?;
            let (dropped, set_aside) = locked_act_waiting(
                &git,
                &folder.common,
                &LockName::Folders,
                &key,
                wait,
                &KillPidProbe,
                VERB,
                Some(NOTHING_SET_ASIDE),
                || {
                    drop_attempts_set_aside(&git, log, &System, zone, request, &saved, actor, folder_wait(wait))
                        .map_err(|error| set_aside_lock_fault(&error).unwrap_or_else(|| not_removed_report("drop", &error)))
                },
            )
            .map_err(|report| with_remade_lines(report, &remade))?;
            Ok((dropped_report(&dropped, &remade), set_aside))
        })
    })
}
