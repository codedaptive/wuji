//! run_absorb: `ccwuji absorb [--key <key>] [--json]`, the agent verb that folds its request folder's unsaved fixes
//! into the request's own commits that last touched those lines (SPEC-cli 02, "ccwuji absorb"); join's absorb does
//! the rewrite.
//! No unit test: it takes the lock, snapshots, runs git, join's absorb and the op log; absorb_join_refusal,
//! absorb_paths, absorb_refusal, absorb_report and nothing_to_absorb_report are its decisions and have their tests.
//! The integration tests crates/cli/tests/save_join_runs/absorb.rs cover, with the ccwuji binary as a child process
//! in a request folder made by the folder verbs in a throwaway repository: a fix to each of two saved commits is
//! folded into each, a new line no commit touched is left and stays unsaved, every file is kept and the index stands
//! at the new tip, and undo puts the request back with the files unchanged; a kill after absorb's op and before the
//! index move leaves status giving next ccwuji absorb, and the next absorb finishes it
//! (absorb_killed_before_the_index_move_is_finished_by_the_next_absorb), as does the next save
//! (absorb_killed_before_the_index_move_is_finished_by_save); an index that is elsewhere then (read-tree of the base)
//! is left alone, the next absorb is nothing-to-absorb and status shows no stalled move
//! (absorb_killed_before_the_index_move_leaves_an_index_elsewhere_alone); an attempt folder whose try
//! branch is gone refuses absorb, naming its path, exit 3 with next `wait for the harness to keep or drop the
//! attempts` (absorb_refuses_an_orphan_attempt_folder).

use ::join::AbsorbAnswer;
use folders::attempts_left;
use gitio::Oid;
use oplog::KillPidProbe;
use snapshot::{refused_paths, saved_paths, snapshot_folder_formatted, SaveRule};

use super::{absorb_join_refusal, absorb_paths, absorb_refusal, absorb_report, nothing_to_absorb_report};
use crate::args::no_arguments_report;
use crate::join::{attempt_refusal, finish_pending_move, moved_before, RequestRun};
use crate::lock::locked_act;
use crate::report::{failure_report, snapshot_step_failure, Report};
use crate::save::{cap_refused_line, save_rule_for, save_run_for};
use crate::shell::ShellContext;
use crate::status::next_as_status;

const VERB: &str = "absorb";

/// Any argument is no_arguments_report's usage report, and an attempt folder attempt_refusal's, before any lock. The
/// run is save_run_for's for absorb (the request's branch, its snapshot target, join-<zone> and the key, which names
/// the lock's holder only) and the rule save_rule_for's with no named paths. Under the lock, recover run first: act.
pub fn run_absorb(context: &ShellContext) -> Report {
    let args = &context.args;
    if let Some(usage) = no_arguments_report(VERB, &args.rest, args.json) {
        return usage;
    }
    if let Some(refusal) = context.folder.as_ref().and_then(|folder| attempt_refusal(VERB, &folder.record)) {
        return refusal;
    }
    let run = match save_run_for(context, VERB) {
        Ok(run) => run,
        Err(report) => return report,
    };
    let Some(config) = &context.config else {
        return failure_report(VERB, "absorb runs with the Wuji config, and the shell gave it none");
    };
    let rule = save_rule_for(&run.folder.record, config.save_refuse.as_deref(), &[]);
    locked_act(&run.git, &run.folder.common, &run.lock, &run.key, &KillPidProbe, VERB, || act(context, &run, &rule))
        .unwrap_or_else(|report| report)
}

/// The pending move finished first (finish_pending_move; its refusal is the report). Then absorb_refusal over the
/// paused join (join's paused_join) and the request's attempts (folders' attempts_left: its try branches and its
/// orphan attempt folders), with nothing taken. Then the snapshot as save takes it (snapshot_folder_formatted, with
/// the configured formatter if any, the excludes and the cap); the cap's files are listed in save's words
/// (cap_refused_line) after the report's own lines and stay unsaved. The changed paths are saved_paths from the
/// request tip's tree to the snapshot's; none is nothing_to_absorb_report with next as status gives. Else
/// absorb_paths splits them by refused_paths under `rule`, and join's absorb runs with the record's base, the
/// snapshot's tree and the paths to fold; its error is absorb_join_refusal's, naming the snapshot ref when the
/// snapshot moved it. Absorbed sets the folder's index to the new tip's tree, its files untouched. The report
/// is absorb_report's, each rewritten commit named by its subject (its message's first line), done_next as status
/// gives.
fn act(context: &ShellContext, run: &RequestRun, rule: &SaveRule) -> Result<Report, Report> {
    finish_pending_move(run, VERB, &|error| snapshot_step_failure(VERB, &error, None))?;
    if let Some(refusal) = absorb_refusal(paused(run)?, &attempts(run)?) {
        return Ok(refusal);
    }
    let (git, folder, settings) = (&run.git, &run.folder.toplevel, &run.settings);
    let fail = |error: &dyn std::fmt::Display| failure_report(VERB, &error.to_string());
    let (excludes, formatter) = (&settings.excludes, settings.formatter.as_ref());
    let taken = snapshot_folder_formatted(folder, &run.target, excludes, settings.cap_bytes, formatter)
        .map_err(|error| snapshot_step_failure(VERB, &error, None))?;
    let moved = moved_before(false, taken.written, &run.request_ref);
    let cap_lines: Vec<String> = taken.refused.iter().map(cap_refused_line).collect();
    let Some(tip) = git.read_ref(&run.request_ref).map_err(|error| fail(&error))? else {
        return Err(failure_report(VERB, &format!("{} is gone, so nothing was absorbed", run.request_ref)));
    };
    let tip_tree = git.commit_info(&tip).map_err(|error| fail(&error))?.tree;
    let saved = saved_paths(git, &tip_tree, &taken.tree)
        .map_err(|error| snapshot_step_failure(VERB, &error, moved.as_deref()))?;
    if saved.is_empty() {
        return Ok(nothing_to_absorb_report(cap_lines, &next_as_status(context, run, VERB)));
    }
    let (fold, rule_left) = absorb_paths(&saved, &refused_paths(rule, &saved));
    let (zone, actor, base) = (&run.target.zone, &run.target.actor, &run.folder.record.base);
    let answer = ::join::absorb(git, zone, &run.request_ref, base, &taken.tree, &fold, actor)
        .map_err(|error| absorb_join_refusal(&error, moved.as_deref()))?;
    let done_next = match &answer {
        AbsorbAnswer::Absorbed { to, .. } => {
            let tree = git.commit_info(to).map_err(|error| fail(&error))?.tree;
            git.set_index(folder, &tree).map_err(|error| fail(&error))?;
            next_as_status(context, run, VERB)
        }
        _ => String::new(),
    };
    let subject_of = |id: &Oid| {
        git.commit_info(id).map(|info| info.message.lines().next().unwrap_or_default().to_string()).unwrap_or_default()
    };
    let report = absorb_report(&answer, &rule_left, &subject_of, &done_next);
    Ok(Report { lines: report.lines.into_iter().chain(cap_lines).collect(), ..report })
}

/// Whether a join is paused in the run's folder (join's paused_join); a state it cannot read is failure_report.
fn paused(run: &RequestRun) -> Result<bool, Report> {
    ::join::paused_join(&run.folder.git_dir)
        .map(|paused| paused.is_some())
        .map_err(|error| failure_report(VERB, &error.to_string()))
}

/// What of the request's attempts remains (folders' attempts_left): its try branches by full ref name, then each
/// attempt folder whose try branch is gone, by path; a git failure is failure_report.
fn attempts(run: &RequestRun) -> Result<Vec<String>, Report> {
    attempts_left(&run.git, &run.target.zone, &run.target.request)
        .map_err(|error| failure_report(VERB, &error.to_string()))
}
