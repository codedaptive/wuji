use verbs::report::{hooked_commit_refusal_report, snapshot_step_failure, with_moved_first, Holder, Report};
use wuji_api::LogOps;
use wuji_types::{SaveError, SaveOutcome, SaveRule, SnapshotTarget};

use super::{join_save_subject, moved_before, save_from_formatted, RequestRun};
use crate::save::{checkout_paths_refused_report, paths_refused_report};

const VERB: &str = "join";

const JOIN_NOTHING_MOVED: &str =
    "no save commit was written, the branch did not move and nothing was joined; the snapshot ref may have moved";

pub(crate) fn save_work<L: LogOps>(
    run: &RequestRun,
    log: &L,
    rule: &SaveRule,
    finish_written: bool,
) -> Result<(SaveOutcome, bool), Report> {
    let (SnapshotTarget::Request { request: name, .. } | SnapshotTarget::Checkout { actor: name, .. }) = &run.target;
    let (saved, _, written) =
        save_from_formatted(&run.git, log, &run.target, &join_save_subject(name), &run.settings, rule).map_err(
            |(error, written)| {
                let moved = moved_before(false, finish_written || written, &run.request_ref);
                match (error, &run.target) {
                    (SaveError::Snapshot(error), target) => {
                        snapshot_step_failure(
                            VERB, &error, moved.as_deref(), Holder::of(target), Some(&run.folder.toplevel),
                        )
                    }
                    (SaveError::HookRefused(refusal), _) => {
                        let report = hooked_commit_refusal_report(VERB, &refusal, JOIN_NOTHING_MOVED);
                        Report { lines: with_moved_first(moved.as_deref(), report.lines), ..report }
                    }
                    (SaveError::PathsRefused { paths }, SnapshotTarget::Request { .. }) => {
                        paths_refused_report(VERB, &paths, moved.as_deref())
                    }
                    (SaveError::PathsRefused { paths }, SnapshotTarget::Checkout { .. }) => Report {
                        verb: VERB.to_string(),
                        ..checkout_paths_refused_report(&paths, moved.as_deref())
                    },
                }
            },
        )?;
    Ok((saved.outcome, finish_written || written))
}
