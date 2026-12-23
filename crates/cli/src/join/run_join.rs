use ::join::{BaseJoinWith, PartnerName, Settled};
use oplog::KillPidProbe;
use snapshot::{SaveError, SaveOutcome, SaveRule};
use wuji_api::LogOps;

use super::follow_answer::follow_answer;
use super::{
    finish_pending_move, join_names, join_paused_refusal, join_refusal_report, join_report, join_save_subject,
    moved_before, partners_to_join, request_run_for, save_from_formatted, JoinOutcome, RequestRun,
};
use crate::with_op_log;
use crate::config::{origin_tip, with_receipts};
use crate::lock::locked_act_waiting;
use crate::report::{
    failure_report, hooked_commit_refusal_report, snapshot_step_failure, with_moved_first, with_settled, Report,
};
use crate::request_base::{read_request_base, request_base_of};
use crate::save::{paths_refused_report, save_rule_for};
use crate::shell::ShellContext;
use crate::zone_pause::find_paused_zone;

const VERB: &str = "join";

/// What a hook's refusal of join's save left: the refused commit is the save's, before any join step, while the
/// snapshot steps before it may have written.
const JOIN_NOTHING_MOVED: &str =
    "no save commit was written, the branch did not move and nothing was joined; the snapshot ref may have moved";

pub fn run_join(context: &ShellContext) -> Report {
    let (with, run) = match join_names(context).and_then(|with| Ok((with, request_run_for(context, VERB)?))) {
        Ok(read) => read,
        Err(report) => return report,
    };
    let rule = save_rule_for(&run.folder.record, run.config.save_refuse.as_deref(), &[]);
    with_op_log(&run.git, &run.folder.common, |log| {
        let joined = || act(&run, log, &rule, &with);
        match locked_act_waiting(&run.git, &run.folder.common, &run.lock, &run.key, context.join_wait(), &KillPidProbe, VERB, None, joined) {
            Ok(report) | Err(report) => report,
        }
    })
}

fn act<L: LogOps>(run: &RequestRun, log: &L, rule: &SaveRule, with: &[PartnerName]) -> Result<Report, Report> {
    let (finished_move, finish_written) =
        finish_pending_move(run, log, VERB, &|error| snapshot_step_failure(VERB, &error, None))?;
    let recorded = read_request_base(run.folder).map_err(|why| {
        let (report, moved) = (failure_report(VERB, &why), moved_before(false, finish_written, &run.request_ref));
        Report { lines: with_moved_first(moved.as_deref(), report.lines), ..report }
    })?;
    let (save, snapshot_written) = save_work(run, rule, finish_written)?;
    let moved = moved_before(save.written, snapshot_written, &run.request_ref);
    let (folder, actor, base) = (&run.folder.toplevel, &run.target.actor, request_base_of(&recorded));
    let (git, zone, request_ref) = (&run.git, &run.target.zone, &run.request_ref);
    join_paused_refusal(find_paused_zone(git, zone), zone, folder, moved.as_deref())?;
    let names = partners_to_join(with, &recorded);
    let origin = origin_tip(&run.config.origin_branch, |rev| git.rev_parse(rev)).map_err(|error| {
        let report = failure_report(VERB, &error.to_string());
        Report { lines: with_moved_first(moved.as_deref(), report.lines), ..report }
    })?;
    let joined = with_receipts(run.config, |receipts| {
        ::join::join_on_base_with_origin_settling(
            git, folder, zone, request_ref, &base, origin.as_ref(), &names, actor, receipts,
        )
    });
    let Settled { answer: BaseJoinWith { answer, as_zone }, settled } =
        joined.map_err(|error| join_refusal_report(VERB, &error, moved.as_deref()))?;
    let zone_folder = follow_answer(run, log, &answer, moved.as_deref())?;
    let (request_ref, zone) = (request_ref.clone(), zone.clone());
    let outcome =
        JoinOutcome { request_ref, snapshot_written, finished_move, save, answer, as_zone, zone, zone_folder };
    Ok(with_settled(join_report(&outcome), &settled, "zone"))
}

/// Saves the folder through save_from_formatted (the formatter's one snapshot, then the save from it), returning the
/// save and whether the snapshot ref moved by its end (`finish_written`: the finished move's snapshot moved it; or
/// the formatter's snapshot), checking its changed paths against `rule`. A failure of any step names what the steps
/// before it moved: a snapshot or save error through snapshot_step_failure, a hook's refusal through
/// hooked_commit_refusal_report with that line first, a path the rule refuses through paths_refused_report with that
/// line first (nothing saved or joined). Always
/// run: save writes no commit when the folder's tree equals HEAD's.
fn save_work(run: &RequestRun, rule: &SaveRule, finish_written: bool) -> Result<(SaveOutcome, bool), Report> {
    let subject = join_save_subject(&run.target.request);
    let (saved, _, written) =
        save_from_formatted(&run.git, &run.folder.toplevel, &run.target, &subject, &run.settings, rule)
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
