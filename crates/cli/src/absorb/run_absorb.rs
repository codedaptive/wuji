use folders::attempts_left;
use snapshot::{saved_paths, snapshot_folder_formatted};
use verbs::lock::locked_act_waiting;
use verbs::report::{failure_report, snapshot_step_failure, Report};
use wuji_api::LogOps;
use wuji_api::{GitFolder, GitObjects, GitRefs};
use wuji_system::System;
use wuji_types::{refused_paths, AbsorbAnswer, Oid, SaveRule};

use super::{absorb_join_refusal, absorb_paths, absorb_refusal, absorb_report, nothing_to_absorb_report};
use crate::args::no_arguments_report;
use crate::join::{attempt_refusal, finish_pending_move, moved_before, RequestRun};
use crate::lock::wait_notice;
use crate::moot::note_recovered;
use crate::save::{cap_refused_line, save_rule_for, save_run_for};
use crate::shell::ShellContext;
use crate::status::next_as_status;
use crate::with_op_log;

const VERB: &str = "absorb";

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
    let rule = save_rule_for(&run.folder.record, run.config.save_refuse.as_deref(), &[]);
    with_op_log(&run.git, &run.folder.common, |log| {
        note_recovered(locked_act_waiting(log, &run.lock, &run.key, context.join_wait(), &wait_notice, VERB, None, || {
            act(context, &run, log, &rule)
        }))
    })
    .unwrap_or_else(|report| report)
}

fn act<L: LogOps>(context: &ShellContext, run: &RequestRun, log: &L, rule: &SaveRule) -> Result<Report, Report> {
    finish_pending_move(run, log, VERB, &|error| snapshot_step_failure(VERB, &error, None))?;
    if let Some(refusal) = absorb_refusal(paused(run)?, &attempts(run)?) {
        return Ok(refusal);
    }
    let (git, folder, settings) = (&run.git, &run.folder.toplevel, &run.settings);
    let fail = |error: &dyn std::fmt::Display| failure_report(VERB, &error.to_string());
    let (excludes, formatter) = (&settings.excludes, settings.formatter.as_ref());
    let taken =
        snapshot_folder_formatted(git, log, &System, &System, &run.target, excludes, settings.cap_bytes, formatter)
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
    let answer = ::join::absorb(git, log, zone, &run.request_ref, base, &taken.tree, &fold, actor)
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

fn paused(run: &RequestRun) -> Result<bool, Report> {
    ::join::paused_join(&System, &run.folder.git_dir)
        .map(|paused| paused.is_some())
        .map_err(|error| failure_report(VERB, &error.to_string()))
}

/// What of the request's attempts remains (folders' attempts_left): its try branches by full ref name, then each
/// attempt folder whose try branch is gone, by path; a git failure is failure_report.
fn attempts(run: &RequestRun) -> Result<Vec<String>, Report> {
    attempts_left(&run.git, &run.target.zone, &run.target.request)
        .map_err(|error| failure_report(VERB, &error.to_string()))
}
