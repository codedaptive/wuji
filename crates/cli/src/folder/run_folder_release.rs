//! run_folder_release: `ccwuji folder release <request folder path>`, a request taken off its partners: its own commits
//! replayed onto the zone commit its partner merge was made on, its record rewritten to that commit with no partners,
//! and its folder moved as a plain join's rebase moves it (SPEC-cli 05).
//! No sibling test: it takes a real lock and runs git, the op log, snapshot, join and folders;
//! folder_kind_refusal_tests, release_paused_report_tests and release_report_tests cover its decisions, and join's own
//! pieces (finish_pending_move, save_from_formatted, rewrite_record_to, move_refusal_report) are covered where they
//! live. The integration test
//! crates/cli/tests/folder_runs/run_folder_release_tests.rs covers it through the binary: a clean release and its
//! repeat (not-on-partners), a conflicted release that keeps the request where it was, and a zone folder refused.

use std::path::Path;

use ::join::{paused_join, release_partners, ReleaseAnswer};
use folders::attempts::attempts_of;
use folders::plan::request_branch;
use folders::{move_folder, FolderError};
use gitio::Git;
use oplog::{KillPidProbe, LockName};
use snapshot::{SaveError, SaveRule, SnapshotTarget};

use super::{folder_error_report, folder_kind_refusal, release_paused_report, release_report};
use crate::config::{snapshot_settings_for, Config};
use crate::context::{context_report, read_folder_context};
use crate::join::{
    finish_pending_move, join_refusal_report, move_refusal_report, moved_before, rewrite_record_to,
    save_from_formatted, RequestRun,
};
use crate::lock::locked_act;
use crate::opkey::op_key;
use crate::report::{failure_report, hooked_commit_refusal_report, snapshot_step_failure, with_moved_first, Report};
use crate::request_base::{read_request_base, recorded_base_of, request_base_of};
use crate::save::{paths_refused_report, save_rule_for};
use crate::shell::ShellContext;

const VERB: &str = "folder";

/// What a hook's refusal of the release's save left: the snapshot step before it may have written.
const NOTHING_MOVED: &str =
    "no save commit was written, the branch did not move and nothing was released; the snapshot ref may have moved";

/// `path` is taken from `cwd` when relative and read as the folder whose worktree holds it (read_folder_context; its
/// error is context_report's); a zone or attempt folder is folder_kind_refusal's. Under join-<zone> after recover
/// (locked_act), keyed by --key or op_key("folder-release", the folder), the request run as join's: release.
pub fn run_folder_release(context: &ShellContext, config: &Config, cwd: &Path, path: &Path) -> Report {
    let folder = match read_folder_context(&cwd.join(path)) {
        Ok(folder) => folder,
        Err(error) => return context_report(VERB, &error),
    };
    if let Some(report) = folder_kind_refusal("release", &folder.toplevel, &folder.record) {
        return report;
    }
    let (zone, Some(request)) = (folder.record.zone.clone(), folder.record.request.clone()) else {
        return failure_report(VERB, "this folder's record names no request");
    };
    let branch = match request_branch(&zone, &request) {
        Ok(branch) => branch,
        Err(error) => return failure_report(VERB, &error.to_string()),
    };
    let run = RequestRun {
        git: Git::new(&folder.toplevel),
        folder: &folder,
        settings: snapshot_settings_for(config),
        target: SnapshotTarget { zone: zone.clone(), request, attempt: None, actor: context.actor.clone() },
        request_ref: format!("refs/heads/{branch}"),
        lock: LockName::Join(zone),
        key: op_key(context.args.key.as_deref(), "folder-release", &folder.toplevel, &[]),
    };
    let rule = save_rule_for(&folder.record, config.save_refuse.as_deref(), &[]);
    locked_act(&run.git, &folder.common, &run.lock, &run.key, &KillPidProbe, VERB, || release(&run, &rule))
        .unwrap_or_else(|report| report)
}

/// A paused join is release_paused_report; an attempt left is AttemptsRemain (folder_error_report). Then a pending
/// folder move is finished as join finishes one, and the record read: no partners is release_report's
/// not-on-partners, nothing saved. Otherwise the work is saved as join saves it, and join's release_partners
/// answers (its error join_refusal_report's). Released: the record rewritten to the new base with no partners
/// (rewrite_record_to), then the folder moved from the old tip to the new (move_folder, saved true from that save;
/// a refusal move_refusal_report's). Every report after the save names what it moved first.
fn release(run: &RequestRun, rule: &SaveRule) -> Result<Report, Report> {
    let (git, folder, target) = (&run.git, run.folder, &run.target);
    let failed = |why: String| failure_report(VERB, &why);
    if paused_join(&folder.git_dir).map_err(|error| failed(error.to_string()))?.is_some() {
        return Err(release_paused_report(&folder.toplevel));
    }
    let refs = git.list_refs("refs/heads/").map_err(|error| failed(error.to_string()))?;
    let worktrees = git.worktree_list().map_err(|error| failed(error.to_string()))?;
    let attempts: Vec<String> =
        attempts_of(&target.zone, &target.request, &refs, &worktrees).into_iter().map(|a| a.branch).collect();
    if !attempts.is_empty() {
        let remain = FolderError::AttemptsRemain { path: folder.toplevel.clone(), attempts };
        return Err(folder_error_report("release", &remain));
    }
    let (_, finish_written) = finish_pending_move(run, VERB, &|error| snapshot_step_failure(VERB, &error, None))?;
    let recorded = read_request_base(folder).map_err(failed)?;
    if recorded.partners.is_empty() {
        return Ok(release_report(&target.request, &ReleaseAnswer::NotOnPartners, None));
    }
    let moved = save_work(run, rule, finish_written)?;
    let moved = moved.as_deref();
    let answer = release_partners(git, &target.zone, &run.request_ref, &request_base_of(&recorded), &target.actor)
        .map_err(|error| Report { verb: VERB.to_string(), ..join_refusal_report(&error, moved) })?;
    if let ReleaseAnswer::Released { from, to, base } = &answer {
        let done = format!("released: {} moved from {from} to {to}, replayed onto {}", run.request_ref, base.base);
        rewrite_record_to(run, VERB, Ok(Some(recorded_base_of(base))), Some(&done), moved)?;
        move_folder(git, &folder.toplevel, from, to, true, &target.actor, None)
            .map_err(|error| Report { verb: VERB.to_string(), ..move_refusal_report(&error, vec![done], moved) })?;
    }
    Ok(release_report(&target.request, &answer, moved))
}

/// Saves the folder as join saves it (save_from_formatted, the subject "<request>: work saved at release"), checking
/// its changed paths against `rule`, and answers moved_before's line for what the save and the snapshots before it
/// moved. A failure names what the steps before it moved: a snapshot or save error through snapshot_step_failure, a
/// hook's refusal through hooked_commit_refusal_report, a path the rule refuses through paths_refused_report with the
/// harness's next (nothing saved or released in either).
fn save_work(run: &RequestRun, rule: &SaveRule, finish_written: bool) -> Result<Option<String>, Report> {
    let subject = format!("{}: work saved at release", run.target.request);
    let folder = &run.folder.toplevel;
    let (saved, _, written) = save_from_formatted(&run.git, folder, &run.target, &subject, &run.settings, rule)
        .map_err(|(error, written)| {
            let moved = moved_before(false, finish_written || written, &run.request_ref);
            match error {
                SaveError::Snapshot(error) => snapshot_step_failure(VERB, &error, moved.as_deref()),
                SaveError::HookRefused(refusal) => {
                    let report = hooked_commit_refusal_report(VERB, &refusal, NOTHING_MOVED);
                    Report { lines: with_moved_first(moved.as_deref(), report.lines), ..report }
                }
                SaveError::PathsRefused { paths } => Report {
                    next: format!(
                        "have the request's agent save those paths or take them out, then ccwuji folder release {} \
                         --actor <name>",
                        folder.display()
                    ),
                    ..paths_refused_report(VERB, &paths, moved.as_deref())
                },
            }
        })?;
    Ok(moved_before(saved.outcome.written, finish_written || written, &run.request_ref))
}
