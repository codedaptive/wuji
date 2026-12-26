use folders::Folders;
use verbs::config::{origin_tip, with_receipts};
use verbs::context::FolderContext;
use verbs::lock::locked_act_waiting;
use verbs::report::{failure_report, snapshot_step_failure, with_moved_first, with_settled, Holder, Report};
use verbs::request_base::{read_request_base, request_base_of};
use verbs::zone_pause::find_paused_zone;
use wuji_api::{GitRefs, LogOps};
use wuji_system::System;
use wuji_types::{BaseJoinWith, ListedRecord, PartnerName, SaveRule, Settled};

use super::follow_answer::follow_answer;
use super::join_paused_refusal::join_paused_refusal;
use super::{
    finish_pending_move, join_names, join_refusal_report, join_report, moved_before, partners_to_join, request_run_for,
    run_checkout_join, save_work, JoinOutcome, RequestRun,
};
use crate::lock::wait_notice;
use crate::moot::note_recovered;
use crate::save::{request_of_target, save_rule_for};
use crate::shell::ShellContext;
use crate::{record_for_verb, with_op_log};

const VERB: &str = "join";

pub fn run_join(context: &ShellContext) -> Report {
    if let Some(folder @ FolderContext { record: ListedRecord::Checkout(record), .. }) = &context.folder {
        return run_checkout_join(context, folder, record);
    }
    let read = join_names(context).and_then(|with| {
        let run = request_run_for(context, VERB)?;
        let record = record_for_verb(VERB, run.folder)?;
        Ok((with, record, run.config.require_origin_branch(VERB)?, run))
    });
    let (with, record, origin_branch, run) = match read {
        Ok(read) => read,
        Err(report) => return report,
    };
    let rule = save_rule_for(record, run.config.save_refuse.as_deref(), &[]);
    with_op_log(&run.git, &run.folder.common, |log| {
        let joined = || act(&run, log, &rule, &with, origin_branch);
        let wait = context.join_wait();
        match note_recovered(locked_act_waiting(log, &run.lock, &run.key, wait, &wait_notice, VERB, None, joined)) {
            Ok(report) | Err(report) => report,
        }
    })
}

fn act<L: LogOps>(
    run: &RequestRun,
    log: &L,
    rule: &SaveRule,
    with: &[PartnerName],
    origin_branch: &str,
) -> Result<Report, Report> {
    let (finished_move, finish_written) = finish_pending_move(run, log, VERB, &[], &|error| {
        snapshot_step_failure(VERB, &error, None, Holder::Request, Some(&run.folder.toplevel))
    })?;
    let folders = Folders::new(&run.git, log, &System);
    let recorded = read_request_base(&folders, run.folder).map_err(|why| {
        let (report, moved) = (failure_report(VERB, &why), moved_before(false, finish_written, &run.request_ref));
        Report { lines: with_moved_first(moved.as_deref(), report.lines), ..report }
    })?;
    let (save, snapshot_written) = save_work(run, log, rule, finish_written)?;
    let moved = moved_before(save.written, snapshot_written, &run.request_ref);
    let (zone, _, actor) = request_of_target(&run.target, &run.folder.toplevel, VERB)?;
    let (folder, base) = (&run.folder.toplevel, request_base_of(&recorded));
    let (git, request_ref) = (&run.git, &run.request_ref);
    join_paused_refusal(find_paused_zone(git, &folders, &System, zone), zone, folder, moved.as_deref())?;
    let names = partners_to_join(with, &recorded);
    let origin = origin_tip(origin_branch, |rev| git.rev_parse(rev)).map_err(|error| {
        let report = failure_report(VERB, &error.to_string());
        Report { lines: with_moved_first(moved.as_deref(), report.lines), ..report }
    })?;
    let joined = with_receipts(run.config, |receipts| {
        ::join::join_on_base_with_origin_settling(
            git, log, &System, folder, zone, request_ref, &base, origin.as_ref(), &names, actor, receipts,
        )
    });
    let Settled { answer: BaseJoinWith { answer, as_zone }, settled } =
        joined.map_err(|error| join_refusal_report(VERB, &error, moved.as_deref(), Holder::Request, Some(folder)))?;
    let zone_folder = follow_answer(run, log, &answer, moved.as_deref())?;
    let (request_ref, zone) = (request_ref.clone(), zone.to_string());
    let outcome =
        JoinOutcome { request_ref, snapshot_written, finished_move, save, answer, as_zone, zone, zone_folder };
    Ok(with_settled(join_report(&outcome), &settled, "zone"))
}
