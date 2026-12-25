use folders::Folders;
use snapshot::snapshot_folder;
use verbs::config::with_receipts;
use verbs::lock::locked_act_waiting;
use verbs::report::{failure_report, snapshot_step_failure, with_moved_first, with_settled, Report};
use verbs::request_base::{read_request_base, recorded_base_of};
use wuji_api::LogOps;
use wuji_system::System;
use wuji_types::{snap_ref, FolderError, FolderKind, JoinAnswer, JoinRunError};

use super::{
    resolve_move_refusal_report, resolve_partners_report, resolve_refusal_report, resolve_report, run_zone_resolve,
    ResolveOutcome,
};
use crate::folder::move_folder_with_config;
use crate::join::{
    finish_pending_move, index_back_to_old_tip, moved_before, request_run_for, rewrite_record_to, RequestRun,
};
use crate::lock::wait_notice;
use crate::moot::note_recovered;
use crate::shell::ShellContext;
use crate::with_op_log;

const VERB: &str = "resolve";

pub fn run_resolve(context: &ShellContext) -> Report {
    if context.folder.as_ref().is_some_and(|folder| folder.record.kind == FolderKind::Zone) {
        return run_zone_resolve(context);
    }
    let run = match request_run_for(context, VERB) {
        Ok(run) => run,
        Err(report) => return report,
    };
    let snapshot_ref = match snap_ref(&run.target.zone, &run.target.request) {
        Ok(name) => name,
        Err(error) => return failure_report(VERB, &error.to_string()),
    };
    with_op_log(&run.git, &run.folder.common, |log| {
        let resolved = || act(&run, log, &snapshot_ref);
        let wait = context.join_wait();
        match note_recovered(locked_act_waiting(log, &run.lock, &run.key, wait, &wait_notice, VERB, None, resolved)) {
            Ok(report) | Err(report) => report,
        }
    })
}

fn act<L: LogOps>(run: &RequestRun, log: &L, snapshot_ref: &str) -> Result<Report, Report> {
    let (finished_move, finish_written) =
        finish_pending_move(run, log, VERB, &|error| snapshot_step_failure(VERB, &error, None))?;
    read_request_base(&Folders::new(&run.git, log, &System), run.folder).map_err(|why| {
        let (report, moved) = (failure_report(VERB, &why), moved_before(false, finish_written, &run.request_ref));
        Report { lines: with_moved_first(moved.as_deref(), report.lines), ..report }
    })?;
    let (folder, actor) = (&run.folder.toplevel, &run.target.actor);
    let taken = snapshot_folder(&run.git, log, &System, &run.target, &run.settings.excludes, run.settings.cap_bytes)
        .map_err(|error| {
            snapshot_step_failure(VERB, &error, moved_before(false, finish_written, &run.request_ref).as_deref())
        })?;
    let snapshot_written = finish_written || taken.written;
    let moved = moved_before(false, snapshot_written, &run.request_ref);
    let resolved = with_receipts(run.config, |receipts| {
        ::join::resolve_on_base_settling(&run.git, log, &System, folder, &taken.tree, actor, receipts)
    });
    let wuji_types::Settled { answer: (answer, base), settled } = resolved.map_err(|error| {
        let report = resolve_refusal_report(&error, moved.as_deref(), "ccwuji resolve");
        match error {
            JoinRunError::NothingToResolve { .. } => with_settled(report, &[], "zone"),
            _ => report,
        }
    })?;
    if let JoinAnswer::Rebased { from, to, folder_tree, .. } = &answer {
        let done = format!("rebased: {} moved from {from} to {to}", run.request_ref);
        let rewritten = base.as_ref().map(|resolved| recorded_base_of(&resolved.base));
        rewrite_record_to(run, VERB, Ok(rewritten), Some(&done), moved.as_deref())?;
        move_folder_with_config(&run.git, log, run.config, folder, from, to, folder_tree.as_ref(), actor, run.folders_wait)
        .map_err(|error| {
            let report = resolve_move_refusal_report(&error, snapshot_ref, &taken.commit, vec![done], moved.as_deref());
            match error {
                FolderError::MoveRefused { .. } => match folder_tree {
                    Some(tree) => index_back_to_old_tip(&run.git, folder, from, tree, report),
                    None => report,
                },
                _ => report,
            }
        })?;
    }
    let report = resolve_report(&ResolveOutcome {
        request_ref: run.request_ref.clone(),
        finished_move,
        snapshot_ref: snapshot_ref.to_string(),
        snapshot_written,
        snapshot_commit: taken.commit,
        answer,
        kept_merge: base
            .as_ref()
            .filter(|resolved| resolved.left_partners.is_empty() && !resolved.base.partners.is_empty())
            .map(|resolved| resolved.base.base.clone()),
    });
    let report = match &base {
        Some(resolved) => resolve_partners_report(report, resolved),
        None => report,
    };
    Ok(with_settled(report, &settled, "zone"))
}
