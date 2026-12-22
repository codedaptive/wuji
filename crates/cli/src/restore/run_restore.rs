use std::path::Path;

use gitio::Git;
use oplog::{ApplyOutcome, KillPidProbe, OpCaller};

use super::{
    folders_on_refs, folders_to_move, follow_zone_folders, move_restored_folders, restore_error_report, restore_key,
    restore_lock, restore_moves, restore_refusal, restore_report,
};
use crate::args::{usage_report, UsageError};
use crate::config::{snapshot_settings_for, Config, SnapshotSettings};
use crate::context::{repository_error, repository_report};
use crate::lock::locked_act_waiting;
use crate::report::{failure_report, Report};
use crate::shell::ShellContext;
use crate::zone_pause::refuse_if_paused;

const VERB: &str = "restore";

/// What the act under the lock runs with.
struct Restore<'a> {
    context: &'a ShellContext,
    config: &'a Config,
    git: Git,
    common: &'a Path,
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
    let lock = match restore_lock(refs, &config.origin_branch, &config.integration_branch) {
        Ok(lock) => lock,
        Err(reason) => return usage(reason),
    };
    let git = Git::new(cwd);
    let common = match git.common_dir() {
        Ok(common) => common,
        Err(error) => return repository_report(VERB, &repository_error(cwd, error)),
    };
    let key = restore_key(args.key.as_deref(), &common, op_id, refs);
    let settings = snapshot_settings_for(config);
    let run = Restore { context, config, git, common: &common, key, op_id, refs, settings };
    locked_act_waiting(&run.git, run.common, &lock, &run.key, context.join_wait(), &KillPidProbe, VERB, None, || act(&run)).unwrap_or_else(|report| report)
}

/// 0. a refs/heads/zone/<z> of a zone paused in its zone folder refused, nothing restored (refuse_if_paused, under
///    the join-<z> lock restore_lock chose); 1. the folders on the refs (folders_on_refs); 2. the moves, and whether
///    a done record with the key gave them (restore_moves); 3. which request and attempt folders need a move, which a repeat leaves alone because their ref
///    has moved on since its done record, and which are unsaved, checked on a repeat that moved the folder's snapshot
///    ref against that ref's old value from the done record (folders_to_move);
/// 4. restore_refusal, with nothing moved; 5. oplog::restore with the protected refs (a Failed outcome moves no
///    folder); 6. the folders moved from the outcome record's moves (move_restored_folders); 7. restore_report, naming
///    the folders left alone and the zone folders followed: after Done or Repeated, the folder on each
///    refs/heads/zone/<z> the record moved is brought to its restored value or left on its partner merge
///    (follow_zone_folders), under the join-<z> lock restore_lock chose; on a repeat whose zone ref has moved on
///    since, that folder joins the folders left alone instead.
fn act(run: &Restore) -> Result<Report, Report> {
    let (git, common, actor) = (&run.git, run.common, &run.context.actor);
    for zone in run.refs.iter().filter_map(|refname| refname.strip_prefix("refs/heads/zone/")) {
        refuse_if_paused(git, VERB, zone, "nothing was restored")?;
    }
    let oplog_refusal = |error: oplog::OplogError| restore_error_report(&error, &error.to_string());
    let found = folders_on_refs(git, run.refs).map_err(|what| failure_report(VERB, &what))?;
    let (moves, repeated) = restore_moves(git, common, &run.key, run.op_id, run.refs).map_err(oplog_refusal)?;
    let (needing, in_place, unsaved, mut left_alone) =
        folders_to_move(git, &found, &moves, repeated, &run.settings, actor)?;
    if let Some(refusal) = restore_refusal(&found, &unsaved, &moves) {
        return Err(refusal);
    }
    let caller =
        OpCaller { key: run.key.clone(), actor: actor.clone(), reason: format!("ccwuji restore {}", run.op_id) };
    let outcome = oplog::restore(git, common, run.op_id, run.refs, &caller, &run.context.protected)
        .map_err(oplog_refusal)?;
    let (moved, zone_folders) = match &outcome {
        ApplyOutcome::Done(record) | ApplyOutcome::Repeated(record) => {
            let repeated = matches!(outcome, ApplyOutcome::Repeated(_));
            let moved = move_restored_folders(git, run.config, &needing, run.op_id, record, actor, run.context.folders_wait)?;
            let (followed, zones_left) = follow_zone_folders(git, run.config, common, record, repeated);
            left_alone.extend(zones_left);
            (moved, followed)
        }
        ApplyOutcome::Failed(_) => (Vec::new(), Vec::new()),
    };
    Ok(restore_report(&outcome, run.op_id, &moved, &in_place, &left_alone, &zone_folders))
}
