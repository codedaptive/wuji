use gitio::Git;
use snapshot::save;
use verbs::report::{hooked_commit_refusal_report, with_moved_first, Report};
use wuji_system::System;
use wuji_types::{SaveError, SaveRule};

use super::{paths_refused_report, save_step_failure, SavedLocal};
use crate::join::{finish_pending_move, moved_before, save_from_formatted, RequestRun};

pub fn save_local(
    run: &RequestRun,
    log: &oplog::Log<'_, Git>,
    sentence: &str,
    rule: &SaveRule,
) -> Result<SavedLocal, Report> {
    let (git, target, settings) = (&run.git, &run.target, &run.settings);
    let moved_line = |snapshot_written: bool| moved_before(false, snapshot_written, &run.request_ref);
    let (finished, finish_wrote) = finish_pending_move(run, log, "save", &|error| save_step_failure(&error, None))?;
    let (saved, formatted, snapshot_written) = match &settings.formatter {
        Some(_) => {
            let (saved, formatted, written) = save_from_formatted(git, log, target, sentence, settings, rule)
                .map_err(|(error, written)| save_hooks_failure(error, moved_line(finish_wrote || written).as_deref()))?;
            (saved.outcome, formatted, finish_wrote || written)
        }
        None => {
            let saved = save(git, log, &System, target, sentence, &settings.excludes, settings.cap_bytes, rule)
                .map_err(|error| save_hooks_failure(error, moved_line(finish_wrote).as_deref()))?;
            (saved, None, finish_wrote)
        }
    };
    Ok(SavedLocal { saved, formatted, finished, moved: moved_line(snapshot_written) })
}

const SAVE_LINE: &str = "no save commit was written and the branch did not move; the snapshot ref may have moved";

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
