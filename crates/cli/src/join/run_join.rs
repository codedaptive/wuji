//! `ccwuji join`: finishes a folder move a kill or a refused move left (a rebase's, a joined partner request's or an
//! undo's), saves the folder's work, joins the request to its zone on the base its folder record names, rewrites that
//! record when the join replayed the request onto a zone tip, and moves the folder after a rebase or a joined partner
//! request, all under the zone's join lock after recover; in an attempt folder it runs nothing. Each conflicted path
//! the config's `receipts` list matches is settled to the zone's side, and the report lists those paths as `settled`.
//! No unit test: it runs git, the formatter and the op log, and takes a real lock; the unit tests in src/join
//! (request_run_for_tests, parse_join_args_tests, join_names_tests, partners_to_join_tests, save_part_tests,
//! join_report_tests, base_answer_part_tests, join_refusal_report_tests, partners_conflicted_report_tests and
//! move_refusal_report_tests) and in src (snapshot_settings_for_tests, join_save_subject_tests, save_rule_for_tests,
//! paths_refused_report_tests, saved_part_tests) cover its decisions and reports, and finish_pending_move's header
//! lists the cases of a move left pending. The integration tests
//! crates/cli/tests/save_join_runs/{joins,recovery,processes,save_rule_tests,join_receipts_tests}.rs and
//! resolve_runs/resolve_refusals.rs
//! cover, with the ccwuji binary as a child process in a throwaway repository and a
//! request folder: a request ahead of an unmoved zone fast-forwards it, exit 0 "joined", next "wait for the zone's
//! tests", the zone folder on the zone branch brought along or, when it is not moved, one more line naming it, owner
//! the zone's coordinator, next its refusal's (joins.rs::zone_folder_follows_*), and a repeat answers joined with
//! nothing moved; unsaved edits are saved first as "<request>: work saved at join" on the request branch and joined; a
//! zone moved under the request rebases it, exit 0 "rebased", the folder's
//! files and HEAD at the new tip, next "ccwuji join"; a conflicting zone change is exit 1 listing the files, the join
//! itself moving no ref (the save and snapshot before it may have moved the request branch and the snapshot ref, and
//! the line names them), next "ccwuji resolve"; a pre-commit or commit-msg hook refusing the save is exit 3 refused
//! with the hook's output, nothing saved or joined and neither the request nor the zone moved
//! (joins.rs::join_hook_refusals_leave_request_and_zone_unmoved); an unsaved changed path outside the request's paths
//! is exit 3 refused listing it with why (--json refused_paths), next naming ccwuji save "<sentence>" --path <path>,
//! neither the request nor the zone moved
//! (save_rule_tests.rs::join_refuses_unsaved_outside_paths_without_moving_branches); a local edit in the way of the
//! folder move is exit 3 listing the paths, and once moved aside the next join finishes the move; a missing zone branch
//! is exit 3 owned by the zone's coordinator; a word that is not a `--with`, or a `--with` partner check_partner_names
//! refuses, is exit 2 with join's usage; a `--with` partner zone the config does not name is exit 3
//! unknown_zone_report, before the lock (partner_join_tests::join_with_unknown_zone_is_refused_with_nothing_moved); an
//! attempt folder is exit 3 naming its number with nothing run; a zone paused in its zone folder is exit 3 after the
//! save, nothing joined, next cd to the zone folder, resolve, cd back to the request folder, then join
//! (join_paused_refusal_tests; across_kits/zone_pause/join_resolve.rs); a held join lock is exit 4; a configured
//! formatter runs over the changed files before the save. partner_join_tests.rs covers `--with`: a request partner
//! named at the join rebases onto the merge with it and the record keeps its request, and each `--with` that
//! check_partner_names refuses is exit 2 with join's usage.

use ::join::{BaseJoinWith, PartnerName, Settled};
use oplog::KillPidProbe;
use snapshot::{SaveError, SaveOutcome, SaveRule};

use super::follow_answer::follow_answer;
use super::{
    finish_pending_move, join_names, join_paused_refusal, join_refusal_report, join_report, join_save_subject,
    moved_before, partners_to_join, request_run_for, save_from_formatted, JoinOutcome, RequestRun,
};
use crate::config::with_receipts;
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

/// Takes only `--with` partners (join_names), read and checked before request_run_for. The op key is the verb and
/// the folder with no moves, unless --key gives one. The save checks its paths against save_rule_for's rule with no
/// named paths (join has no --path).
pub fn run_join(context: &ShellContext) -> Report {
    let (with, run) = match join_names(context).and_then(|with| Ok((with, request_run_for(context, VERB)?))) {
        Ok(read) => read,
        Err(report) => return report,
    };
    let rule = save_rule_for(&run.folder.record, run.config.save_refuse.as_deref(), &[]);
    let joined = || act(&run, &rule, &with);
    match locked_act_waiting(&run.git, &run.folder.common, &run.lock, &run.key, context.join_wait(), &KillPidProbe, VERB, joined) {
        Ok(report) | Err(report) => report,
    }
}

/// Finish a pending folder move, then read the record's base and partners (read_request_base), which finishing that
/// move may have rewritten to the base its join op recorded, save, refuse when the zone is paused in its zone folder
/// (join_paused_refusal, with find_paused_zone's answer and this folder), join on that base with partners_to_join's
/// names (join_on_base_with_settling: none means the record's partners, and with none recorded a plain join),
/// settling the conflicted paths the config's `receipts` match to the zone's side, and follow the answer. The
/// snapshot ref moved if the finished move's snapshot or the formatter's snapshot before the save moved it; the save
/// saves from the formatter's snapshot and takes none of its own, and runs the folder's commit hooks. A refused join,
/// a hook's refusal of the save and every report after the save name what the save and those snapshots moved
/// (moved_before's line). A failed snapshot of the pending move names nothing moved,
/// as nothing ran before it; a failed read of the record names what the finished move's snapshot moved.
fn act(run: &RequestRun, rule: &SaveRule, with: &[PartnerName]) -> Result<Report, Report> {
    let (finished_move, finish_written) =
        finish_pending_move(run, VERB, &|error| snapshot_step_failure(VERB, &error, None))?;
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
    let joined = with_receipts(run.config, |receipts| {
        ::join::join_on_base_with_settling(git, folder, zone, request_ref, &base, &names, actor, receipts)
    });
    let Settled { answer: BaseJoinWith { answer, as_zone }, settled } =
        joined.map_err(|error| join_refusal_report(VERB, &error, moved.as_deref()))?;
    let zone_folder = follow_answer(run, &answer, moved.as_deref())?;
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
