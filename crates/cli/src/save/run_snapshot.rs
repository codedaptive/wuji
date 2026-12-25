use std::path::Path;

use gitio::Git;
use snapshot::snapshot_folder_formatted;
use verbs::config::snapshot_settings_for;
use verbs::context::{context_report, FolderContext};
use verbs::lock::{lock_name_for, locked_act_waiting};
use verbs::opkey::op_key;
use verbs::report::{failure_report, Report};
use wuji_system::System;
use wuji_types::{ListedRecord, LockName, SnapshotTarget};

use super::{
    checkout_lock, checkout_target, snapshot_error_report, snapshot_report, snapshot_target_for, zone_folder_refusal,
};
use crate::args::no_arguments_report;
use crate::lock::wait_notice;
use crate::moot::note_recovered;
use crate::shell::ShellContext;
use crate::{checkout_words, record_for_verb, with_op_log};

const VERB: &str = "snapshot";

pub fn run_snapshot(context: &ShellContext, cwd: &Path) -> Report {
    let args = &context.args;
    if let Some(usage) = no_arguments_report(VERB, &args.rest, args.json) {
        return usage;
    }
    let Some(config) = &context.config else {
        return failure_report(VERB, "no config for a verb that needs it; the shell loads it before snapshot runs");
    };
    let folder = match crate::folder_context_at(cwd) {
        Ok(folder) => folder,
        Err(error) => return context_report(VERB, &error),
    };
    let (target, lock) = match target_and_lock(context, &folder) {
        Ok(read) => read,
        Err(refusal) => return refusal,
    };
    let settings = snapshot_settings_for(config);
    let git = Git::new(&folder.toplevel);
    let key = op_key(args.key.as_deref(), VERB, &folder.toplevel, &[]);
    with_op_log(&git, &folder.common, |log| {
        note_recovered(locked_act_waiting(log, &lock, &key, context.join_wait(), &wait_notice, VERB, None, || {
            snapshot_folder_formatted(
                &git,
                log,
                &System,
                &System,
                &target,
                &settings.excludes,
                settings.cap_bytes,
                settings.formatter.as_ref(),
            )
            .map(|outcome| snapshot_report(&outcome))
            .map_err(|error| snapshot_error_report(&error))
        }))
    })
    .unwrap_or_else(|report| match &target {
        SnapshotTarget::Checkout { .. } => checkout_words(report),
        SnapshotTarget::Request { .. } => report,
    })
}

fn target_and_lock(context: &ShellContext, folder: &FolderContext) -> Result<(SnapshotTarget, LockName), Report> {
    if let ListedRecord::Checkout(record) = &folder.record {
        return Ok((checkout_target(record), checkout_lock(VERB, record)?));
    }
    let record = record_for_verb(VERB, folder)?;
    let target =
        snapshot_target_for(record, &context.actor).ok_or_else(|| zone_folder_refusal(&folder.toplevel))?;
    let lock = lock_name_for(context.args.verb.lock, &record.zone).ok_or_else(|| {
        failure_report(VERB, "the verb table gives snapshot no lock; it moves a ref and needs join-<zone>")
    })?;
    Ok((target, lock))
}
