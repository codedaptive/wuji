use gitio::Git;
use snapshot::save;
use verbs::report::{hooked_commit_refusal_report, with_moved_first, Holder, Report};
use wuji_system::System;
use wuji_types::{FormatterRun, SaveError, SaveOutcome, SaveRule, SnapshotTarget};

use super::{checkout_paths_refused_report, paths_refused_report, save_step_failure};
use crate::join::{moved_before, save_from_formatted, RequestRun};

type Committed = (SaveOutcome, Option<FormatterRun>, Option<String>);

pub(crate) fn commit_save(
    run: &RequestRun,
    log: &oplog::Log<'_, Git>,
    sentence: &str,
    rule: &SaveRule,
    finish_wrote: bool,
) -> Result<Committed, Report> {
    let (git, target, settings) = (&run.git, &run.target, &run.settings);
    let moved_line = |snapshot_written: bool| moved_before(false, snapshot_written, &run.request_ref);
    let (saved, formatted, snapshot_written) = match &settings.formatter {
        Some(_) => {
            let (saved, formatted, written) = save_from_formatted(git, log, target, sentence, settings, rule)
                .map_err(|(error, written)| failure(run, error, moved_line(finish_wrote || written).as_deref()))?;
            (saved.outcome, formatted, finish_wrote || written)
        }
        None => {
            let saved = save(git, log, &System, target, sentence, &settings.excludes, settings.cap_bytes, rule)
                .map_err(|error| failure(run, error, moved_line(finish_wrote).as_deref()))?;
            (saved, None, finish_wrote)
        }
    };
    Ok((saved, formatted, moved_line(snapshot_written)))
}

const SAVE_LINE: &str = "no save commit was written and the branch did not move; the snapshot ref may have moved";

fn failure(run: &RequestRun, error: SaveError, moved: Option<&str>) -> Report {
    match (error, &run.target) {
        (SaveError::Snapshot(error), target) => {
            save_step_failure(&error, moved, Holder::of(target), Some(&run.folder.toplevel))
        }
        (SaveError::HookRefused(refusal), _) => {
            let report = hooked_commit_refusal_report("save", &refusal, SAVE_LINE);
            Report { lines: with_moved_first(moved, report.lines), ..report }
        }
        (SaveError::PathsRefused { paths }, SnapshotTarget::Request { .. }) => {
            paths_refused_report("save", &paths, moved)
        }
        (SaveError::PathsRefused { paths }, SnapshotTarget::Checkout { .. }) => {
            checkout_paths_refused_report(&paths, moved)
        }
    }
}
