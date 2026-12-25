use wuji_system::System;
use std::fs;
use std::path::PathBuf;

use folders::read_zone_merge;
use gitio::Git;
use verbs::context::FolderContext;
use verbs::lock::locked_act_waiting;
use verbs::opkey::op_key;
use verbs::report::{failure_report, hooked_commit_refusal_report, Report};
use verbs::zone_pause::refuse_if_paused;
use wuji_api::LogOps;
use wuji_types::{ApplyOutcome, CommitPathsError, CommitPathsFailure, CommitPathsOutcome, LockName, Oid, RefMove};

use super::tip_for_commit::tip_for_commit;
use super::write_pending_commit::write_pending_commit;
use super::{
    commit_files_report, commit_paths_error_report, moved_since_read_refusal, on_merge_refusal, same_staged_report,
    squash_zone_next, zone_commit_apply_report, zone_commit_op, PendingCommit,
};
use crate::lock::wait_notice;
use crate::moot::note_recovered;
use crate::shell::ShellContext;
use crate::with_op_log;

const VERB: &str = "commit-files";
/// The pending marker's file name in the zone folder's own git dir.
const MARKER: &str = "wuji-commit-files-pending";

pub(super) fn run_commit_files_zone(
    context: &ShellContext,
    folder: &FolderContext,
    paths: &[PathBuf],
    message: &str,
) -> Report {
    let zone = folder.record.zone.as_str();
    let merge = match read_zone_merge(&System, &folder.git_dir) {
        Ok(merge) => merge,
        Err(error) => return failure_report(VERB, &format!("the record of {}: {error}", folder.toplevel.display())),
    };
    if let Some(report) = on_merge_refusal(zone, &folder.toplevel, merge.as_ref()) {
        return report;
    }
    let git = Git::new(&folder.toplevel);
    let key = op_key(context.args.key.as_deref(), VERB, &folder.toplevel, &[]);
    let join_lock = LockName::Join(zone.to_string());
    with_op_log(&git, &folder.common, |log| {
        note_recovered(locked_act_waiting(log, &join_lock, &key, context.join_wait(), &wait_notice, VERB, None, || {
            let folders = ::folders::Folders::new(&git, log, &System);
            let nothing = format!("nothing was committed and zone/{zone} did not move");
            refuse_if_paused(&git, &folders, &System, VERB, zone, &nothing)?;
            let (tip, index_at_tip) = tip_for_commit(&git, folder, &folder.git_dir.join(MARKER), paths)?;
            commit_and_move(context, &git, log, folder, &tip, index_at_tip, paths, message)
        }))
    })
    .unwrap_or_else(|report| report)
}

#[allow(clippy::too_many_arguments, reason = "each input is a distinct fact of the move or landing")]
fn commit_and_move<L: LogOps>(
    context: &ShellContext,
    git: &Git,
    log: &L,
    folder: &FolderContext,
    tip: &Oid,
    index_at_tip: bool,
    paths: &[PathBuf],
    message: &str,
) -> Result<Report, Report> {
    let (zone, top, marker) = (folder.record.zone.as_str(), folder.toplevel.as_path(), &folder.git_dir.join(MARKER));
    let zone_ref = format!("refs/heads/zone/{zone}");
    let next = squash_zone_next(zone);
    write_pending_commit(marker, &PendingCommit { tip: tip.clone(), paths: paths.to_vec() })?;
    let commit = match snapshot::commit_paths(git, &System, tip, paths, message) {
        Ok(CommitPathsOutcome::Committed { commit, .. }) => commit,
        Ok(CommitPathsOutcome::Same) if index_at_tip => {
            let _ = fs::remove_file(marker);
            return Ok(commit_files_report(&zone_ref, tip, None, paths, next));
        }
        Ok(CommitPathsOutcome::Same) => return Ok(same_staged_report(&zone_ref, tip, paths)),
        Err(CommitPathsFailure::Paths(error @ CommitPathsError::IndexNotSet { .. })) => {
            return Err(commit_paths_error_report(VERB, &error))
        }
        Err(CommitPathsFailure::Paths(error)) => {
            let _ = fs::remove_file(marker);
            return Err(commit_paths_error_report(VERB, &error));
        }
        Err(CommitPathsFailure::HookRefused(refusal)) => {
            if index_at_tip {
                let _ = fs::remove_file(marker);
            }
            return Err(hooked_commit_refusal_report(
                VERB,
                &refusal,
                &format!("no commit was written; {zone_ref} did not move and the folder's index is as it was"),
            ));
        }
    };
    let one = RefMove { refname: zone_ref.clone(), old: Some(tip.clone()), new: commit.clone() };
    let key = op_key(context.args.key.as_deref(), VERB, top, &[one]);
    let op = zone_commit_op(zone, tip, &commit, &key, &context.actor, log.new_op_id(), log.unix_now());
    match log.apply_protected(&op, &context.protected) {
        Ok(ApplyOutcome::Done(record) | ApplyOutcome::Repeated(record)) => {
            let _ = fs::remove_file(marker);
            let moved = record.moves.iter().find(|one| one.refname == zone_ref).map_or(&commit, |one| &one.new);
            Ok(commit_files_report(&zone_ref, tip, Some(moved), paths, next))
        }
        Ok(ApplyOutcome::Failed(_)) => Err(moved_since_read_refusal(zone, top, tip, paths)),
        Err(error) => Err(zone_commit_apply_report(VERB, &zone_ref, &commit, &error)),
    }
}
