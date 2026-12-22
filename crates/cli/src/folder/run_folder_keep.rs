use std::path::Path;

use folders::plan::{attempt_branch, request_branch};
use folders::{keep_set_aside, remake_orphans, FolderError, SetAside};
use gitio::{Git, GitError};
use oplog::LockName;
use snapshot::{folder_saved_state, snapshot_folder, SnapshotTarget};

use super::{
    attempts_saved, folder_error_report, keep_move_refused_report, kept_report, move_folder_with_config,
    not_removed_report, pending_keep_move, request_folder_refusal, request_unsaved, set_aside_locked,
};
use crate::config::{snapshot_settings_for, Config};
use crate::context::{context_report, read_folder_context, FolderContext};
use crate::join::snapshot_failure;
use crate::opkey::op_key;
use crate::report::{failure_report, Report};
use crate::save::snapshot_target_for;
use crate::shell::ShellContext;

const VERB: &str = "folder";

pub fn run_folder_keep(context: &ShellContext, config: &Config, cwd: &Path, k: u32) -> Report {
    let folder = match read_folder_context(cwd) {
        Ok(folder) => folder,
        Err(error) => return context_report(VERB, &error),
    };
    if let Some(refusal) = request_folder_refusal("folder keep <k>", &folder.record) {
        return refusal;
    }
    let Some(target) = snapshot_target_for(&folder.record, &context.actor) else {
        return failure_report(VERB, "the request folder's record names no request");
    };
    let git = Git::new(&folder.toplevel);
    let key = op_key(context.args.key.as_deref(), "folder-keep", &folder.toplevel, &[]);
    let lock = LockName::Join(target.zone.clone());
    set_aside_locked(&git, &folder.common, &lock, &key, context.join_wait(), VERB, true, || {
        keep_under_lock(&git, &folder, &target, config, k)
    })
}

fn keep_under_lock(
    git: &Git,
    folder: &FolderContext,
    target: &SnapshotTarget,
    config: &Config,
    k: u32,
) -> Result<(Report, Vec<SetAside>), Report> {
    let (zone, request, actor) = (&target.zone, &target.request, &target.actor);
    let refused = |error: FolderError| folder_error_report("keep", &error);
    let git_failed = |error: GitError| failure_report(VERB, &error.to_string());
    let settings = snapshot_settings_for(config);
    let (excludes, cap) = (&settings.excludes, settings.cap_bytes);
    let plan_refused = |error| refused(FolderError::Plan(error));
    let request_ref = format!("refs/heads/{}", request_branch(zone, request).map_err(plan_refused)?);
    let kept_branch = format!("refs/heads/{}", attempt_branch(zone, request, k).map_err(plan_refused)?);
    if git.read_ref(&kept_branch).map_err(git_failed)?.is_none() {
        let records =
            oplog::read_op_log(&folder.common).map_err(|error| failure_report(VERB, &error.to_string()))?.records;
        let branch_at = git.read_ref(&request_ref).map_err(git_failed)?;
        if let Some((old, new)) = pending_keep_move(&records, &request_ref, &kept_branch, branch_at.as_ref()) {
            // The snapshot's refused list is not a refusal here: move_folder_with_receipts keeps untracked files that
            // are not receipts, so a cap-refused file that is not a receipt stays untouched.
            snapshot_folder(&folder.toplevel, target, excludes, cap).map_err(|error| snapshot_failure(VERB, error))?;
            let report = match move_folder_with_config(git, config, &folder.toplevel, &old, &new, None, actor) {
                Ok(_) => kept_report(k, &old, &new, &[], true),
                Err(error) => keep_move_refused_report(k, &old, &new, true, &error),
            };
            return Ok((report, Vec::new()));
        }
    }
    let state =
        folder_saved_state(&folder.toplevel, target, excludes, cap).map_err(|error| snapshot_failure(VERB, error))?;
    if !state.saved || !state.refused.is_empty() {
        return Err(request_unsaved(&folder.toplevel));
    }
    // remake_orphans first: an orphan has no branch for folder_saved_state to read until it is re-made.
    // It sets each orphan's index, re-applies its cone (which may write that attempt's files) and makes its try
    // branch; it drops nothing and a repeat finds them made. keep_set_aside then refuses an unsaved attempt before it
    // sets aside any folder or moves any branch.
    let remade = remake_orphans(git, zone, request, actor).map_err(refused)?;
    let saved = attempts_saved(git, zone, request, &settings, actor)?;
    let (old, new, set_aside) =
        keep_set_aside(git, zone, request, k, &saved, actor).map_err(|error| not_removed_report("keep", &error))?;
    let report = match move_folder_with_config(git, config, &folder.toplevel, &old, &new, None, actor) {
        Ok(_) => kept_report(k, &old, &new, &remade, false),
        Err(error) => keep_move_refused_report(k, &old, &new, false, &error),
    };
    Ok((report, set_aside))
}
