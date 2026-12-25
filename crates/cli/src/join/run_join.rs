use folders::Folders;
use verbs::config::{origin_tip, with_receipts};
use verbs::lock::locked_act_waiting;
use verbs::report::{
    failure_report, hooked_commit_refusal_report, snapshot_step_failure, with_moved_first, with_settled, Report,
};
use verbs::request_base::{read_request_base, request_base_of};
use verbs::zone_pause::find_paused_zone;
use wuji_api::{GitRefs, LogOps};
use wuji_system::System;
use wuji_types::{BaseJoinWith, PartnerName, SaveError, SaveOutcome, SaveRule, Settled};

use super::follow_answer::follow_answer;
use super::{
    finish_pending_move, join_names, join_paused_refusal, join_refusal_report, join_report, join_save_subject,
    moved_before, partners_to_join, request_run_for, save_from_formatted, JoinOutcome, RequestRun,
};
use crate::lock::wait_notice;
use crate::moot::note_recovered;
use crate::save::{paths_refused_report, request_of_target, save_rule_for};
use crate::shell::ShellContext;
use crate::{record_for_verb, with_op_log};

const VERB: &str = "join";

/// What a hook's refusal of join's save left: the refused commit is the save's, before any join step, while the
/// snapshot steps before it may have written.
const JOIN_NOTHING_MOVED: &str =
    "no save commit was written, the branch did not move and nothing was joined; the snapshot ref may have moved";

pub fn run_join(context: &ShellContext) -> Report {
    let read = join_names(context).and_then(|with| {
        let run = request_run_for(context, VERB)?;
        Ok((with, record_for_verb(VERB, run.folder)?, run))
    });
    let (with, record, run) = match read {
        Ok(read) => read,
        Err(report) => return report,
    };
    let rule = save_rule_for(record, run.config.save_refuse.as_deref(), &[]);
    with_op_log(&run.git, &run.folder.common, |log| {
        let joined = || act(&run, log, &rule, &with);
        let wait = context.join_wait();
        match note_recovered(locked_act_waiting(log, &run.lock, &run.key, wait, &wait_notice, VERB, None, joined)) {
            Ok(report) | Err(report) => report,
        }
    })
}

fn act<L: LogOps>(run: &RequestRun, log: &L, rule: &SaveRule, with: &[PartnerName]) -> Result<Report, Report> {
    let (finished_move, finish_written) =
        finish_pending_move(run, log, VERB, &|error| snapshot_step_failure(VERB, &error, None))?;
    let folders = Folders::new(&run.git, log, &System);
    let recorded = read_request_base(&folders, run.folder).map_err(|why| {
        let (report, moved) = (failure_report(VERB, &why), moved_before(false, finish_written, &run.request_ref));
        Report { lines: with_moved_first(moved.as_deref(), report.lines), ..report }
    })?;
    let (save, snapshot_written) = save_work(run, log, rule, finish_written)?;
    let moved = moved_before(save.written, snapshot_written, &run.request_ref);
    let (zone, _, actor) = request_of_target(&run.target, VERB)?;
    let (folder, base) = (&run.folder.toplevel, request_base_of(&recorded));
    let (git, request_ref) = (&run.git, &run.request_ref);
    join_paused_refusal(find_paused_zone(git, &folders, &System, zone), zone, folder, moved.as_deref())?;
    let names = partners_to_join(with, &recorded);
    let origin = origin_tip(&run.config.origin_branch, |rev| git.rev_parse(rev)).map_err(|error| {
        let report = failure_report(VERB, &error.to_string());
        Report { lines: with_moved_first(moved.as_deref(), report.lines), ..report }
    })?;
    let joined = with_receipts(run.config, |receipts| {
        ::join::join_on_base_with_origin_settling(
            git, log, &System, folder, zone, request_ref, &base, origin.as_ref(), &names, actor, receipts,
        )
    });
    let Settled { answer: BaseJoinWith { answer, as_zone }, settled } =
        joined.map_err(|error| join_refusal_report(VERB, &error, moved.as_deref()))?;
    let zone_folder = follow_answer(run, log, &answer, moved.as_deref())?;
    let (request_ref, zone) = (request_ref.clone(), zone.to_string());
    let outcome =
        JoinOutcome { request_ref, snapshot_written, finished_move, save, answer, as_zone, zone, zone_folder };
    Ok(with_settled(join_report(&outcome), &settled, "zone"))
}

fn save_work<L: LogOps>(
    run: &RequestRun,
    log: &L,
    rule: &SaveRule,
    finish_written: bool,
) -> Result<(SaveOutcome, bool), Report> {
    let (_, request, _) = request_of_target(&run.target, VERB)?;
    let subject = join_save_subject(request);
    let (saved, _, written) =
        save_from_formatted(&run.git, log, &run.target, &subject, &run.settings, rule)
            .map_err(|(error, written)| {
                let moved = moved_before(false, finish_written || written, &run.request_ref);
                match error {
                    SaveError::Snapshot(error) => snapshot_step_failure(VERB, &error, moved.as_deref()),
                    SaveError::HookRefused(refusal) => {
                        let report = hooked_commit_refusal_report(VERB, &refusal, JOIN_NOTHING_MOVED);
                        Report { lines: with_moved_first(moved.as_deref(), report.lines), ..report }
                    }
                    SaveError::PathsRefused { paths } => paths_refused_report(VERB, &paths, moved.as_deref()),
                }
            })?;
    let moved = finish_written || written;
    Ok((saved.outcome, moved))
}
