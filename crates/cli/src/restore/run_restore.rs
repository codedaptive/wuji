use std::path::Path;

use folders::Folders;
use gitio::Git;
use wuji_types::OpCaller;
use verbs::args::{usage_report, UsageError};
use verbs::config::{snapshot_settings_for, Config, SnapshotSettings};
use verbs::context::{repository_error, repository_report};
use verbs::lock::locked_act_waiting;
use verbs::report::{failure_report, Report};
use verbs::zone_pause::refuse_if_paused;
use wuji_api::GitRepo;
use wuji_system::System;
use wuji_types::ApplyOutcome;

use super::{
    folders_on_refs, folders_to_move, follow_zone_folders, move_restored_folders, restore_error_report, restore_key,
    restore_lock, restore_moves, restore_refusal, restore_report,
};
use crate::lock::wait_notice;
use crate::moot::note_recovered;
use crate::shell::ShellContext;
use crate::with_op_log;

const VERB: &str = "restore";

/// What the act under the lock runs with.
struct Restore<'a> {
    context: &'a ShellContext,
    config: &'a Config,
    git: Git,
    key: String,
    op_id: &'a str,
    refs: &'a [String],
    settings: SnapshotSettings,
}

pub fn run_restore(context: &ShellContext, cwd: &Path) -> Report {
    let args = &context.args;
    let usage = |reason: String| usage_report(&UsageError { verb: Some(VERB.to_string()), reason, json: args.json });
    let Some((op_id, refs)) = args.rest.split_first() else {
        return usage("restore needs an op id, then at least one full ref name".to_string());
    };
    let Some(config) = &context.config else {
        return failure_report(VERB, "no config for a verb that needs it; the shell loads it before restore runs");
    };
    let landing = config
        .require_origin_branch(VERB)
        .and_then(|origin| Ok((origin, config.require_integration_branch(VERB)?)));
    let lock = match landing.map(|(origin, integration)| restore_lock(refs, origin, integration)) {
        Ok(Ok(lock)) => lock,
        Ok(Err(reason)) => return usage(reason),
        Err(refusal) => return refusal,
    };
    let git = Git::new(cwd);
    let common = match git.common_dir() {
        Ok(common) => common,
        Err(error) => return repository_report(VERB, &repository_error(cwd, error)),
    };
    let key = restore_key(args.key.as_deref(), &common, op_id, refs);
    let settings = snapshot_settings_for(config);
    let run = Restore { context, config, git, key, op_id, refs, settings };
    with_op_log(&run.git, &common, |log| {
        note_recovered(locked_act_waiting(log, &lock, &run.key, context.join_wait(), &wait_notice, VERB, None, || {
            act(&run, log)
        }))
    })
    .unwrap_or_else(|report| report)
}

fn act<L: wuji_api::LogOps>(run: &Restore, log: &L) -> Result<Report, Report> {
    let (git, actor) = (&run.git, &run.context.actor);
    let folders = Folders::new(git, log, &System);
    for zone in run.refs.iter().filter_map(|refname| refname.strip_prefix("refs/heads/zone/")) {
        refuse_if_paused(git, &folders, &System, VERB, zone, "nothing was restored")?;
    }
    let oplog_refusal = |error: wuji_types::OplogError| restore_error_report(&error, &error.to_string());
    let found = folders_on_refs(git, run.refs).map_err(|what| failure_report(VERB, &what))?;
    let (moves, repeated) = restore_moves(git, log, &run.key, run.op_id, run.refs).map_err(oplog_refusal)?;
    let (needing, in_place, unsaved, mut left_alone) =
        folders_to_move(git, &found, &moves, repeated, &run.settings, actor)?;
    if let Some(refusal) = restore_refusal(&found, &unsaved, &moves) {
        return Err(refusal);
    }
    let caller =
        OpCaller { key: run.key.clone(), actor: actor.clone(), reason: format!("ccwuji restore {}", run.op_id) };
    let outcome = log.restore(run.op_id, run.refs, &caller, &run.context.protected).map_err(oplog_refusal)?;
    let (moved, zone_folders) = match &outcome {
        ApplyOutcome::Done(record) | ApplyOutcome::Repeated(record) => {
            let repeated = matches!(outcome, ApplyOutcome::Repeated(_));
            let moved =
                move_restored_folders(git, log, run.config, &needing, run.op_id, record, actor, run.context.folders_wait)?;
            let (followed, zones_left) = follow_zone_folders(git, log, run.config, record, repeated);
            left_alone.extend(zones_left);
            (moved, followed)
        }
        ApplyOutcome::Failed(_) => (Vec::new(), Vec::new()),
    };
    Ok(restore_report(&outcome, run.op_id, &moved, &in_place, &left_alone, &zone_folders))
}
