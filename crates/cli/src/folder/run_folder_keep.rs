use std::path::Path;
use std::time::Duration;

use folders::{keep_set_aside, remake_orphans};
use gitio::Git;
use snapshot::{folder_saved_state, snapshot_folder};
use verbs::config::{snapshot_settings_for, Config};
use verbs::context::{context_report, FolderContext};
use verbs::join::snapshot_failure;
use verbs::lock::{locked_act_waiting, set_aside_lock_fault, NOTHING_SET_ASIDE};
use verbs::opkey::op_key;
use verbs::report::{failure_report, own_git_failure, Holder, Report};
use wuji_system::System;
use wuji_api::{GitRefs, LogOps};
use wuji_types::{attempt_branch, request_branch, FolderError, GitError, LockName, SetAside, SnapshotTarget};

use super::{
    attempts_saved, folder_error_report, keep_move_refused_report, kept_report, move_folder_with_config,
    not_removed_report, own_folder_gone, pending_keep_move, remake_stopped_report, request_folder_refusal, request_unsaved,
    set_aside_locked, with_remade_lines,
};
use crate::join::moved_before;
use crate::lock::{folder_wait, wait_notice};
use crate::moot::note_recovered;
use crate::save::{request_of_target, snapshot_target_for};
use crate::shell::ShellContext;
use crate::{record_for_verb, with_op_log};

const VERB: &str = "folder";

pub fn run_folder_keep(context: &ShellContext, config: &Config, cwd: &Path, k: u32) -> Report {
    let folder = match crate::folder_context_at(cwd) {
        Ok(folder) => folder,
        Err(error) => return context_report(VERB, &error),
    };
    let record = match record_for_verb(VERB, &folder) {
        Ok(record) => record,
        Err(refusal) => return refusal,
    };
    if let Some(refusal) = request_folder_refusal("folder keep <k>", record) {
        return refusal;
    }
    let Some(target) = snapshot_target_for(record, &context.actor) else {
        return failure_report(VERB, "the request folder's record names no request");
    };
    let git = Git::new(&folder.toplevel);
    let key = op_key(context.args.key.as_deref(), "folder-keep", &folder.toplevel, &[]);
    let lock = LockName::Join(record.zone.clone());
    with_op_log(&git, &folder.common, |log| {
        set_aside_locked(log, (&lock, None), &key, context.join_wait(), VERB, true, || {
            keep_under_lock(&git, log, &folder, &target, config, k, &key, context.folders_wait)
        })
    })
}

#[allow(clippy::too_many_arguments)]
fn keep_under_lock<L: LogOps>(
    git: &Git,
    log: &L,
    folder: &FolderContext,
    target: &SnapshotTarget,
    config: &Config,
    k: u32,
    key: &str,
    folders_wait: Duration,
) -> Result<(Report, Vec<SetAside>), Report> {
    let (zone, request, actor) = request_of_target(target, &folder.toplevel, VERB)?;
    let refused = |error: FolderError| folder_error_report("keep", &error);
    let git_failed = |error: GitError| own_git_failure(VERB, &error, Some(&folder.toplevel), &error.to_string());
    let settings = snapshot_settings_for(config);
    let (excludes, cap) = (&settings.excludes, settings.cap_bytes);
    let plan_refused = |error| refused(FolderError::Plan(error));
    let request_ref = format!("refs/heads/{}", request_branch(zone, request).map_err(plan_refused)?);
    let kept_branch = format!("refs/heads/{}", attempt_branch(zone, request, k).map_err(plan_refused)?);
    if git.read_ref(&kept_branch).map_err(git_failed)?.is_none() {
        let records =
            crate::read_local_op_log(&folder.common).map_err(|error| failure_report(VERB, &error.to_string()))?;
        let branch_at = git.read_ref(&request_ref).map_err(git_failed)?;
        if let Some((old, new)) = pending_keep_move(&records, &request_ref, &kept_branch, branch_at.as_ref()) {
            let outcome = snapshot_folder(git, log, &System, target, excludes, cap)
                .map_err(|error| snapshot_failure(VERB, error, Holder::Request, Some(&folder.toplevel)))?;
            let report = match move_folder_with_config(git, log, config, &folder.toplevel, &old, &new, None, actor, folders_wait) {
                Ok(_) => kept_report(k, &old, &new, &[], true),
                Err(error) => {
                    let moved = moved_before(false, outcome.written, &request_ref);
                    own_folder_gone(VERB, &error, &folder.toplevel, moved.into_iter().collect())
                        .unwrap_or_else(|| keep_move_refused_report(k, &old, &new, true, &error))
                }
            };
            return Ok((report, Vec::new()));
        }
    }
    let state = folder_saved_state(git, &System, target, excludes, cap)
        .map_err(|error| snapshot_failure(VERB, error, Holder::Request, Some(&folder.toplevel)))?;
    if !state.saved || !state.refused.is_empty() {
        return Err(request_unsaved(&folder.toplevel));
    }
    let remade = remake_orphans(git, log, &System, zone, request, actor, folder_wait(folders_wait))
        .map_err(|stopped| remake_stopped_report("keep", stopped))?;
    let saved = attempts_saved(git, zone, request, &settings, actor)
        .map_err(|report| with_remade_lines(report, &remade))?;
    let (old, new, set_aside) = note_recovered(locked_act_waiting(
        log,
        &LockName::Folders,
        key,
        folders_wait,
        &wait_notice,
        VERB,
        Some(NOTHING_SET_ASIDE),
        || {
            keep_set_aside(git, log, &System, zone, request, k, &saved, actor, folder_wait(folders_wait))
                .map_err(|error| set_aside_lock_fault(&error).unwrap_or_else(|| not_removed_report("keep", &error)))
        },
    ))
    .map_err(|report| with_remade_lines(report, &remade))?;
    let report = match move_folder_with_config(git, log, config, &folder.toplevel, &old, &new, None, actor, folders_wait) {
        Ok(_) => kept_report(k, &old, &new, &remade, false),
        Err(error) => {
            let kept = format!(
                "kept attempt {k}: the request branch moved from {old} to {new}; the attempt folders are removed"
            );
            let earlier = remade.iter()
                .map(|path| format!("re-made the orphan attempt folder {}", path.display()))
                .chain([kept])
                .collect();
            own_folder_gone(VERB, &error, &folder.toplevel, earlier)
                .unwrap_or_else(|| with_remade_lines(keep_move_refused_report(k, &old, &new, false, &error), &remade))
        }
    };
    Ok((report, set_aside))
}
