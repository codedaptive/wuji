use folders::Folders;
use snapshot::snapshot_folder;
use verbs::config::with_receipts;
use verbs::context::FolderContext;
use verbs::lock::locked_act_waiting;
use verbs::report::{failure_report, snapshot_step_failure, with_moved_first, with_settled, Holder, Report};
use verbs::request_base::{base_read_report, read_request_base, recorded_base_of};
use wuji_api::LogOps;
use wuji_system::System;
use wuji_types::{
    snap_ref, FolderError, FolderKind, JoinAnswer, JoinError, JoinRunError, ListedRecord, SnapshotTarget,
};

use super::{
    resolve_move_refusal_report, resolve_partners_report, resolve_refusal_report, resolve_report,
    run_checkout_resolve, run_zone_resolve, with_fresh_replay, with_not_replayed, ResolveOutcome,
};
use crate::folder::{move_folder_with_config, own_folder_gone};
use crate::join::{
    finish_pending_move, index_back_to_old_tip, moved_before, request_run_for, rewrite_record_to, RequestRun,
};
use crate::lock::wait_notice;
use crate::moot::note_recovered;
use crate::save::{request_of_target, rewritten_base_line};
use crate::shell::ShellContext;
use crate::with_op_log;

const VERB: &str = "resolve";

pub fn run_resolve(context: &ShellContext) -> Report {
    match &context.folder {
        Some(folder @ FolderContext { record: ListedRecord::Checkout(record), .. }) => {
            return run_checkout_resolve(context, folder, record);
        }
        Some(FolderContext { record: ListedRecord::Folder(record), .. }) if record.kind == FolderKind::Zone => {
            return run_zone_resolve(context);
        }
        _ => {}
    }
    let read = request_run_for(context, VERB).and_then(|run| {
        let (zone, request, _) = request_of_target(&run.target, &run.folder.toplevel, VERB)?;
        let snapshot_ref = snap_ref(zone, request).map_err(|error| failure_report(VERB, &error.reason))?;
        Ok((run, snapshot_ref))
    });
    let (run, snapshot_ref) = match read {
        Ok(read) => read,
        Err(report) => return report,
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
    let folder = &run.folder.toplevel;
    let (finished_move, finish_written) = finish_pending_move(run, log, VERB, &[], &|error| {
        snapshot_step_failure(VERB, &error, None, Holder::Request, Some(folder))
    })?;
    read_request_base(&Folders::new(&run.git, log, &System), &System, run.folder).map_err(|error| {
        let earlier = moved_before(false, finish_written, &run.request_ref).into_iter().collect();
        base_read_report(VERB, folder, earlier, error)
    })?;
    let (SnapshotTarget::Request { actor, .. } | SnapshotTarget::Checkout { actor, .. }) = &run.target;
    let taken = snapshot_folder(&run.git, log, &System, &run.target, &run.settings.excludes, run.settings.cap_bytes)
        .map_err(|error| {
            let moved = moved_before(false, finish_written, &run.request_ref);
            snapshot_step_failure(VERB, &error, moved.as_deref(), Holder::Request, Some(folder))
        })?;
    let snapshot_written = finish_written || taken.written;
    let moved = moved_before(false, snapshot_written, &run.request_ref);
    let resolved = with_receipts(run.config, |receipts| {
        ::join::resolve_on_base_settling(&run.git, log, &System, folder, &taken.tree, actor, receipts)
    });
    let wuji_types::Settled { answer: (answer, base), settled } =
        resolved.map_err(|error| refusal(run, &error, moved.as_deref()))?;
    if let JoinAnswer::Rebased { from, to, folder_tree, not_replayed, .. } = &answer {
        let listed = |report: Report| with_not_replayed(report, not_replayed);
        let done = format!("rebased: {} moved from {from} to {to}", run.request_ref);
        let onto = base.as_ref().map(|resolved| recorded_base_of(&resolved.base));
        let line = onto.as_ref().map(|onto| rewritten_base_line(folder, &onto.base));
        let before = with_moved_first(moved.as_deref(), Vec::new());
        let written = rewrite_record_to(run, &System, VERB, Ok(onto), &before, Some(&done)).map_err(listed)?;
        move_folder_with_config(&run.git, log, run.config, folder, from, to, folder_tree.as_ref(), actor, run.folders_wait)
        .map_err(|error| {
            let (kept, moved) = (&taken.commit, moved.as_deref());
            let earlier = with_moved_first(moved, [done.clone()].into_iter().chain(line.filter(|_| written)).collect());
            if let Some(gone) = own_folder_gone(VERB, &error, folder, earlier) {
                return listed(gone);
            }
            let report = resolve_move_refusal_report(
                &error, snapshot_ref, kept, vec![done], moved, Holder::Request, "the zone",
            );
            listed(match (error, folder_tree) {
                (FolderError::MoveRefused { .. }, Some(tree)) => {
                    index_back_to_old_tip(&run.git, folder, from, tree, report)
                }
                _ => report,
            })
        })?;
    }
    let report = resolve_report(&ResolveOutcome {
        request_ref: run.request_ref.clone(),
        finished_move,
        snapshot_ref: snapshot_ref.to_string(),
        snapshot_written,
        snapshot_commit: taken.commit,
        answer,
        kept_merge: base.as_ref().and_then(::join::kept_partner_merge).cloned(),
    });
    let report = match &base {
        Some(resolved) => resolve_partners_report(report, resolved),
        None => report,
    };
    Ok(with_settled(report, &settled, "zone"))
}

fn refusal(run: &RequestRun, error: &JoinRunError, moved: Option<&str>) -> Report {
    let report = resolve_refusal_report(error, moved, "ccwuji resolve", Holder::Request, Some(&run.folder.toplevel));
    let git_dir = &run.folder.git_dir;
    match error {
        JoinRunError::NothingToResolve { .. } => with_settled(report, &[], "zone"),
        JoinRunError::Replay(JoinError::PausedOffLine { tip, .. }) => match ::join::paused_join(&System, git_dir) {
            Ok(Some(paused)) => {
                with_fresh_replay(report, tip, &paused.files, &::join::join_state_path(git_dir), "ccwuji join")
            }
            _ => report,
        },
        _ => report,
    }
}
