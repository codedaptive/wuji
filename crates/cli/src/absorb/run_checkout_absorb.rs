use snapshot::{saved_paths, snapshot_folder_formatted};
use verbs::context::{branch_short_name, FolderContext};
use verbs::lock::locked_two_act_waiting;
use verbs::report::{failure_report, snapshot_step_failure, Holder, Report};
use wuji_api::{GitFolder, GitObjects, GitRefs, LogOps};
use wuji_system::System;
use wuji_types::{refused_paths, AbsorbAnswer, CheckoutRecord, JoinRunError, Oid, SaveRule};

use super::run_absorb::absorb_git_failure;
use super::{absorb_join_refusal, absorb_paths, absorb_refusal, absorb_report, nothing_to_absorb_report};
use crate::join::{moved_before, RequestRun};
use crate::lock::wait_notice;
use crate::moot::note_recovered;
use crate::save::{cap_refused_line, checkout_run_for, finish_checkout_move, whole_tree_save_rule};
use crate::shell::ShellContext;
use crate::status::next_as_status;
use crate::with_op_log;

const VERB: &str = "absorb";

pub(crate) fn run_checkout_absorb(context: &ShellContext, folder: &FolderContext, record: &CheckoutRecord) -> Report {
    let run = match checkout_run_for(context, folder, record, VERB) {
        Ok(run) => run,
        Err(report) => return report,
    };
    let rule = whole_tree_save_rule(run.config.save_refuse.as_deref(), &[]);
    with_op_log(&run.git, &folder.common, |log| {
        note_recovered(locked_two_act_waiting(
            log,
            (&run.lock, run.own_lock.as_ref()),
            &run.key,
            context.join_wait(),
            &wait_notice,
            VERB,
            None,
            || act(context, &run, log, record, &rule),
        ))
    })
    .unwrap_or_else(|report| report)
}

fn act<L: LogOps>(
    context: &ShellContext,
    run: &RequestRun,
    log: &L,
    record: &CheckoutRecord,
    rule: &SaveRule,
) -> Result<Report, Report> {
    finish_checkout_move(run, log, VERB, &[])?;
    let paused = ::join::paused_join(&System, &run.folder.git_dir)
        .map_err(|error| failure_report(VERB, &error.to_string()))?;
    if let Some(refusal) = absorb_refusal(paused.is_some(), &[], Holder::Checkout) {
        return Ok(refusal);
    }
    let (git, settings) = (&run.git, &run.settings);
    let own: &std::path::Path = &run.folder.toplevel;
    let fail = |error| absorb_git_failure(run, error, None, None);
    if git.read_ref(&record.parent).map_err(fail)?.is_none() {
        let missing = JoinRunError::ZoneMissing(record.parent.clone());
        return Err(absorb_join_refusal(&missing, None, Holder::Checkout, None));
    }
    let Some(tip) = git.read_ref(&record.branch).map_err(fail)? else {
        let missing = JoinRunError::RequestMissing(record.branch.clone());
        return Err(absorb_join_refusal(&missing, None, Holder::Checkout, None));
    };
    let (excludes, formatter) = (&settings.excludes, settings.formatter.as_ref());
    let taken =
        snapshot_folder_formatted(git, log, &System, &System, &run.target, excludes, settings.cap_bytes, formatter)
            .map_err(|error| snapshot_step_failure(VERB, &error, None, Holder::Checkout, Some(own)))?;
    let moved = moved_before(false, taken.written, &run.request_ref);
    let cap_lines: Vec<String> = taken.refused.iter().map(cap_refused_line).collect();
    let tip_tree = git.commit_info(&tip).map_err(|error| absorb_git_failure(run, error, moved.as_deref(), None))?.tree;
    let saved = saved_paths(git, &tip_tree, &taken.tree)
        .map_err(|error| snapshot_step_failure(VERB, &error, moved.as_deref(), Holder::Checkout, Some(own)))?;
    if saved.is_empty() {
        return Ok(nothing_to_absorb_report(cap_lines, &next_as_status(context, run, VERB)));
    }
    let (fold, rule_left) = absorb_paths(&saved, &refused_paths(rule, &saved));
    let (parent, branch, actor) = (&record.parent, &record.branch, branch_short_name(&record.branch));
    let answer = ::join::absorb_checkout(git, log, parent, branch, &record.base, &taken.tree, &fold, actor)
        .map_err(|error| absorb_join_refusal(&error, moved.as_deref(), Holder::Checkout, Some(own)))?;
    let done_next = match &answer {
        AbsorbAnswer::Absorbed { to, .. } => {
            git.commit_info(to)
                .and_then(|info| git.set_index(own, &info.tree))
                .map_err(|error| absorb_git_failure(run, error, moved.as_deref(), Some(to)))?;
            next_as_status(context, run, VERB)
        }
        _ => String::new(),
    };
    let subject_of = |id: &Oid| {
        git.commit_info(id).map(|info| info.message.lines().next().unwrap_or_default().to_string()).unwrap_or_default()
    };
    let report = absorb_report(&answer, &rule_left, &subject_of, &done_next, Holder::Checkout);
    Ok(Report { lines: report.lines.into_iter().chain(cap_lines).collect(), ..report })
}
