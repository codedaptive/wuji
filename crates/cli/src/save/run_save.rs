use snapshot::save;
use verbs::lock::locked_act_waiting;
use verbs::report::{hooked_commit_refusal_report, with_moved_first, Report};
use wuji_system::System;
use wuji_types::{FolderKind, SaveError};

use super::{paths_refused_report, save_report, save_rule_for, save_run_for, save_sentence, save_step_failure};
use crate::join::{finish_pending_move, moved_before, save_from_formatted};
use crate::lock::wait_notice;
use crate::moot::note_recovered;
use crate::shell::ShellContext;
use crate::status::next_as_status;
use crate::with_op_log;

pub fn run_save(context: &ShellContext) -> Report {
    let (sentence, named) = match save_sentence(&context.args.rest, context.args.json) {
        Ok(read) => read,
        Err(report) => return report,
    };
    let run = match save_run_for(context, "save") {
        Ok(run) => run,
        Err(report) => return report,
    };
    let rule = save_rule_for(&run.folder.record, run.config.save_refuse.as_deref(), &named);
    let (git, target, settings) = (&run.git, &run.target, &run.settings);
    let moved_line = |snapshot_written: bool| moved_before(false, snapshot_written, &run.request_ref);
    with_op_log(&run.git, &run.folder.common, |log| {
        note_recovered(locked_act_waiting(log, &run.lock, &run.key, context.join_wait(), &wait_notice, "save", None, || {
            let (finished, finish_wrote) = finish_pending_move(&run, log, "save", &|error| save_step_failure(&error, None))?;
            let (saved, formatted, snapshot_written) = match &settings.formatter {
                Some(_) => {
                    let (saved, formatted, written) = save_from_formatted(git, log, target, sentence, settings, &rule)
                        .map_err(|(error, written)| {
                            save_hooks_failure(error, moved_line(finish_wrote || written).as_deref())
                        })?;
                    (saved.outcome, formatted, finish_wrote || written)
                }
                None => {
                    let saved =
                        save(git, log, &System, target, sentence, &settings.excludes, settings.cap_bytes, &rule)
                            .map_err(|error| save_hooks_failure(error, moved_line(finish_wrote).as_deref()))?;
                    (saved, None, finish_wrote)
                }
            };
            let moved = moved_line(snapshot_written);
            let attempt_next =
                matches!(run.folder.record.kind, FolderKind::Attempt(_)).then(|| next_as_status(context, &run, "save"));
            Ok(save_report(&saved, formatted.as_ref(), finished.as_ref(), moved.as_deref(), attempt_next.as_deref()))
        }))
    })
    .unwrap_or_else(|report| report)
}

/// What a hook's refusal of save's commit left: no save commit, no branch move, while the snapshot steps before it
/// may have written.
const SAVE_LINE: &str = "no save commit was written and the branch did not move; the snapshot ref may have moved";

/// A save step's error with `moved` (moved_before's line, None when nothing before the failed step moved): Snapshot
/// through save_step_failure, HookRefused through hooked_commit_refusal_report with `moved` first, PathsRefused
/// through paths_refused_report with `moved` first.
fn save_hooks_failure(error: SaveError, moved: Option<&str>) -> Report {
    match error {
        SaveError::Snapshot(error) => save_step_failure(&error, moved),
        SaveError::HookRefused(refusal) => {
            let report = hooked_commit_refusal_report("save", &refusal, SAVE_LINE);
            Report { lines: with_moved_first(moved, report.lines), ..report }
        }
        SaveError::PathsRefused { paths } => paths_refused_report("save", &paths, moved),
    }
}
