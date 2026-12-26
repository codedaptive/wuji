use ::join::Join;
use folders::Folders;
use verbs::config::with_receipts;
use verbs::context::{branch_short_name, FolderContext};
use verbs::lock::locked_two_act_waiting;
use verbs::report::{
    failure_report, folder_gone_report, snapshot_step_failure, with_moved_first, with_settled, Holder, Report,
};
use verbs::request_base::{read_base_of, BaseReadError};
use wuji_api::{JoinOps, LogOps};
use wuji_system::System;
use wuji_types::{CheckoutRecord, Oid, Settled};

use super::{
    checkout_join_moves_parent, checkout_join_refusal_report, checkout_join_report, checkout_join_run,
    follow_checkout_answer, parent_followers, read_checkout_join_facts, refuse_unsaved_followers,
    ParentFollower,
};
use crate::join::{finish_pending_move, moved_before, save_work, PendingMove, RequestRun};
use crate::lock::wait_notice;
use crate::moot::note_recovered;
use crate::save::whole_tree_save_rule;
use crate::shell::ShellContext;
use crate::with_op_log;

const VERB: &str = "join";

pub(crate) fn run_checkout_join(context: &ShellContext, folder: &FolderContext, record: &CheckoutRecord) -> Report {
    let run = match checkout_join_run(context, folder, record, VERB) {
        Ok(run) => run,
        Err(report) => return report,
    };
    with_op_log(&run.git, &folder.common, |log| {
        note_recovered(locked_two_act_waiting(
            log,
            (&run.lock, run.own_lock.as_ref()),
            &run.key,
            context.join_wait(),
            &wait_notice,
            VERB,
            None,
            || act(&run, log, record),
        ))
    })
    .unwrap_or_else(|report| report)
}

fn act<L: LogOps>(run: &RequestRun, log: &L, record: &CheckoutRecord) -> Result<Report, Report> {
    let (finished, finish_written) = finish_pending_move(run, log, VERB, &[], &|error| {
        snapshot_step_failure(VERB, &error, None, Holder::Checkout, Some(&run.folder.toplevel))
    })?;
    let moved = moved_before(false, finish_written, &run.request_ref);
    let moved_first =
        |report: Report| Report { lines: with_moved_first(moved.as_deref(), report.lines), ..report };
    let folders = Folders::new(&run.git, log, &System);
    let base = read_base_of(&folders, &System, run.folder)
        .map_err(|error| match error {
            BaseReadError::Gone => {
                folder_gone_report(VERB, &run.folder.toplevel, with_moved_first(moved.as_deref(), Vec::new()))
            }
            BaseReadError::Failed(why) => moved_first(failure_report(VERB, &why)),
        })?
        .base;
    let facts = read_checkout_join_facts(run, record, &base).map_err(moved_first)?;
    let followers = if checkout_join_moves_parent(&facts) {
        parent_followers(&run.git, &folders, &record.parent).map_err(moved_first)?
    } else {
        Vec::new()
    };
    refuse_unsaved_followers(&folders, branch_short_name(&record.parent), &followers).map_err(moved_first)?;
    save_and_join(run, log, record, &base, &followers, (finished.as_ref(), finish_written))
}

fn save_and_join<L: LogOps>(
    run: &RequestRun,
    log: &L,
    record: &CheckoutRecord,
    base: &Oid,
    followers: &[ParentFollower],
    (finished, finish_written): (Option<&PendingMove>, bool),
) -> Result<Report, Report> {
    let (branch, parent) = (branch_short_name(&record.branch), branch_short_name(&record.parent));
    let rule = whole_tree_save_rule(run.config.save_refuse.as_deref(), &[]);
    let (save, snapshot_written) = save_work(run, log, &rule, finish_written)?;
    let moved = moved_before(save.written, snapshot_written, &run.request_ref);
    let joined = with_receipts(run.config, |receipts| {
        Join::new(&run.git, log, &System).join_checkout(
            &run.folder.toplevel,
            &record.parent,
            &record.branch,
            base,
            branch,
            receipts,
        )
    });
    let own = Some(run.folder.toplevel.as_path());
    let Settled { answer, settled } =
        joined.map_err(|error| checkout_join_refusal_report(VERB, &error, branch, parent, moved.as_deref(), own))?;
    let (part, not_followed) =
        follow_checkout_answer(run, log, (branch, parent), followers, &answer, moved.as_deref())?;
    let report = checkout_join_report(branch, parent, &save, finished, part, not_followed);
    Ok(with_settled(report, &settled, parent))
}
