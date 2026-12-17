//! run_commit_files_zone: `ccwuji commit-files` in a zone folder, named paths committed onto zone/<zone>'s tip by
//! snapshot's commit_paths and the zone branch moved to that commit by one op, under the join-<zone> lock. The folder's
//! pre-commit and commit-msg hooks run before the commit is written, as `git commit` runs them; a refusal is exit 3
//! through hooked_commit_refusal_report, with the hook's output as one text, no commit written and the zone branch
//! unmoved. The folder must stand on the tip, or differ from it only at the paths its own stopped run staged
//! (read_pending_commit), before commit_paths runs, since it writes blobs and sets the folder's index; the named paths
//! are judged by snapshot alone, so a zone folder gets snapshot's refusals as the integration folder does. Before the
//! commit, the pending marker (MARKER) names the tip and the paths, so a repeat after a stop between the index write
//! and the op can tell its own staged paths from a lagging folder's (read_pending_commit). No sibling test: it takes a
//! real lock and runs git, the hooks, snapshot, the op log and the marker file; on_merge_refusal_tests,
//! zone_off_tip_refusal_tests, stopped_run_refusal_tests, moved_since_read_refusal_tests,
//! commit_paths_error_report_tests, zone_commit_op_tests, zone_commit_apply_report_tests, commit_files_report_tests,
//! same_staged_report_tests and squash_zone_next_tests cover its decisions.
//! crates/cli/tests/folder_runs/run_commit_files_tests.rs covers it through the binary: only the named paths committed,
//! the unnamed edit kept in the folder, one op moving zone/<zone> as the actor; a repeat answers same with the ref
//! unmoved; a folder behind its zone's tip refused, next ccwuji folder refresh;
//! commit_files_zone_repeat_after_a_stopped_run_commits_once: a repeat after a stopped run commits once and removes the
//! marker; commit_files_zone_repeat_after_a_stopped_run_and_a_revert_names_staged_paths_until_restored;
//! commit_files_zone_lagging_with_a_staged_named_path_is_refused: a lagging folder with a named path staged refused,
//! the tip unchanged; commit_files_hook_refusals_leave_zone_unmoved: refusing pre-commit and commit-msg hooks exit 3;
//! commit_files_hook_fixed_after_refusal_commits_named_paths. run_folder_refresh_with_tests.rs: a folder on a partner
//! merge refused, its index and zone/<zone> unchanged. across_kits/zone_pause/after_publish_pause.rs
//! (commit_files_refuses_paused_zone): a paused zone refused exit 3, no ref, folder or pause file changed.

use std::fs;
use std::path::PathBuf;

use folders::read_zone_merge;
use gitio::{Git, Oid};
use oplog::{ApplyOutcome, KillPidProbe, LockName, RefMove};
use snapshot::{CommitPathsError, CommitPathsFailure, CommitPathsOutcome};

use super::tip_for_commit::tip_for_commit;
use super::write_pending_commit::write_pending_commit;
use super::{
    commit_files_report, commit_paths_error_report, moved_since_read_refusal, on_merge_refusal, same_staged_report,
    squash_zone_next, zone_commit_apply_report, zone_commit_op, PendingCommit,
};
use crate::context::FolderContext;
use crate::lock::locked_act_waiting;
use crate::opkey::op_key;
use crate::report::{failure_report, hooked_commit_refusal_report, Report};
use crate::shell::ShellContext;
use crate::zone_pause::refuse_if_paused;

const VERB: &str = "commit-files";
/// The pending marker's file name in the zone folder's own git dir.
const MARKER: &str = "wuji-commit-files-pending";

/// A folder whose record names a partner merge (read_zone_merge) is on_merge_refusal's, before any lock and before
/// anything else is read or written; its record unreadable is failure_report. Then under join-<zone> after recover
/// (locked_act_waiting), keyed by --key or op_key("commit-files", the folder) for the lock holder: a zone paused in its zone
/// folder refused before anything is read for the commit (refuse_if_paused, exit 3, next `cd <folder>, then ccwuji
/// resolve --actor <name>`), then the tip checked (tip_for_commit), then the commit written and the branch moved
/// (commit_and_move).
pub(super) fn run_commit_files_zone(
    context: &ShellContext,
    folder: &FolderContext,
    paths: &[PathBuf],
    message: &str,
) -> Report {
    let zone = folder.record.zone.as_str();
    let merge = match read_zone_merge(&folder.git_dir) {
        Ok(merge) => merge,
        Err(error) => return failure_report(VERB, &format!("the record of {}: {error}", folder.toplevel.display())),
    };
    if let Some(report) = on_merge_refusal(zone, &folder.toplevel, merge.as_ref()) {
        return report;
    }
    let git = Git::new(&folder.toplevel);
    let key = op_key(context.args.key.as_deref(), VERB, &folder.toplevel, &[]);
    locked_act_waiting(&git, &folder.common, &LockName::Join(zone.to_string()), &key, context.join_wait(), &KillPidProbe, VERB, || {
        refuse_if_paused(&git, VERB, zone, &format!("nothing was committed and zone/{zone} did not move"))?;
        let (tip, index_at_tip) = tip_for_commit(&git, folder, &folder.git_dir.join(MARKER), paths)?;
        commit_and_move(context, &git, folder, &tip, index_at_tip, paths, message)
    })
    .unwrap_or_else(|report| report)
}

/// The marker written (write_pending_commit), then snapshot's commit_paths onto `tip`, which runs the pre-commit and
/// commit-msg hooks before the commit (a hook refused: hooked_commit_refusal_report; refused or failed otherwise:
/// commit_paths_error_report; Same: nothing moved). Committed: zone_commit_op keyed by --key or op_key("commit-files",
/// the folder, the move), applied with the protected refs. Done or Repeated is commit_files_report to the commit the
/// record moved zone/<zone> to; Failed is moved_since_read_refusal; an op log error is zone_commit_apply_report's (a
/// protected ref's refusal exit 3, a busy op log lock exit 4 saying zone/<zone> did not move, any other exit 5).
/// The marker is removed after Same or a hook refusal with the index at the tip's tree (`index_at_tip`; a refusal comes
/// before the commit and the index write, so the index is as it was), after a commit_paths error other than IndexNotSet
/// (no commit written) and after Done or Repeated. It is kept after Same with the index elsewhere (a stopped run's
/// paths still staged, the files reverted), where the Same names the staged paths with next git restore --staged
/// (same_staged_report) so the run after the restore finds the index at the tip and removes it; after a hook refusal
/// with the index elsewhere, where the index still holds the stopped run's paths and the repeat after the hook is fixed
/// must tell them from a lagging folder's; and after IndexNotSet, a Failed op or an op log error, where the index may
/// hold the named paths and a repeat must tell. A failed removal is ignored: a marker left behind counts only while the
/// index differs from its tip at most at its paths, and after Done or Repeated the next run is AtTip, which reads no
/// marker, and overwrites it. The next of Done, Repeated and Same at the tip is squash_zone_next's `ccwuji squash
/// <zone>`, the zone going in as a fill-in word (report::next_word): one shell word printed, raw in --json.
fn commit_and_move(
    context: &ShellContext,
    git: &Git,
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
    let commit = match snapshot::commit_paths(top, tip, paths, message) {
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
    let op = zone_commit_op(zone, tip, &commit, &key, &context.actor, oplog::new_op_id(), oplog::unix_now());
    match oplog::apply_protected(git, &folder.common, &op, &context.protected) {
        Ok(ApplyOutcome::Done(record) | ApplyOutcome::Repeated(record)) => {
            let _ = fs::remove_file(marker);
            let moved = record.moves.iter().find(|one| one.refname == zone_ref).map_or(&commit, |one| &one.new);
            Ok(commit_files_report(&zone_ref, tip, Some(moved), paths, next))
        }
        Ok(ApplyOutcome::Failed(_)) => Err(moved_since_read_refusal(zone, top, tip, paths)),
        Err(error) => Err(zone_commit_apply_report(VERB, &zone_ref, &commit, &error)),
    }
}
