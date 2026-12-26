use snapshot::snapshot_folder;
use wuji_api::LogOps;
use wuji_system::System;
use wuji_types::{ApplyOutcome, FolderKind, FolderRecord, OpRecord, SnapshotError, ValuedRecord};

use super::folder_step::folder_step;
use super::{
    already_undone_report, failed_undo_report, later_op_refusal, undo_caller, undo_error_report, undo_report,
    with_kept_resolutions, with_restored, UndoStep,
};
use crate::join::RequestRun;
use verbs::context::folder_record_of;
use verbs::report::{attempt_head_next, commit_signing_report, Holder, Report};
use crate::save::snapshot_error_report;
use crate::shell::ShellContext;

const VERB: &str = "undo";

pub(super) fn reverse_and_step<L: LogOps>(
    context: &ShellContext,
    run: &RequestRun,
    log: &L,
    records: &[ValuedRecord],
    index: usize,
    step: UndoStep,
) -> Result<Report, Report> {
    let holder = Holder::of(&run.target);
    let (excludes, cap) = (&run.settings.excludes, run.settings.cap_bytes);
    let kept = snapshot_folder(&run.git, log, &System, &run.target, excludes, cap)
        .map_err(|error| snapshot_refusal(run, &error))?;
    let plain: Vec<OpRecord> = records.iter().map(|valued| valued.record.clone()).collect();
    let target = &plain[index];
    let scope: Vec<String> = target.moves.iter().map(|one| one.refname.clone()).collect();
    if let Some(refusal) = later_op_refusal(&plain, index, &scope, holder) {
        return Err(refusal);
    }
    let caller = undo_caller(target, &context.actor);
    let outcome =
        log.undo(&scope, &caller, &context.protected).map_err(|error| undo_error_report(&error, holder))?;
    let (report, undo_op) = match outcome {
        ApplyOutcome::Done(done) => (undo_report(target, &done.op_id, &kept.commit, step), done.op_id),
        ApplyOutcome::Repeated(done) => (already_undone_report(&done.op_id, &target.op_id, step), done.op_id),
        ApplyOutcome::Failed(failed) => return Err(failed_undo_report(&target.op_id, &failed, holder)),
    };
    let moved = report.lines.split_last().map_or_else(Vec::new, |(_folder_line, moved)| moved.to_vec());
    let restored = folder_step(run, log, step, &records[index], &undo_op, moved)?;
    Ok(restored.iter().fold(report, |report, (join, kept)| with_kept_resolutions(with_restored(report, join), kept)))
}

fn snapshot_refusal(run: &RequestRun, error: &SnapshotError) -> Report {
    let signing = match error {
        SnapshotError::Git(git) => commit_signing_report(VERB, git, None),
        _ => None,
    };
    if let Some(report) = signing {
        return report;
    }
    let report = Report {
        verb: VERB.to_string(),
        ..snapshot_error_report(error, Holder::of(&run.target), Some(&run.folder.toplevel))
    };
    let attempt_branch = match folder_record_of(run.folder) {
        Ok(FolderRecord { kind: FolderKind::Attempt(_), .. }) => run.request_ref.strip_prefix("refs/heads/"),
        Ok(_) | Err(_) => None,
    };
    match attempt_head_next(error, attempt_branch) {
        Some(next) => Report { next, ..report },
        None => report,
    }
}
