use ::join::Join;
use folders::Folders;
use snapshot::snapshot_folder;
use verbs::config::with_receipts;
use verbs::context::{branch_short_name, FolderContext};
use verbs::lock::locked_two_act_waiting;
use verbs::report::{snapshot_step_failure, with_moved_first, with_settled, Holder, Report};
use verbs::request_base::{base_read_report, read_base_of, recorded_base_of};
use wuji_api::{GitRefs, JoinOps, LogOps};
use wuji_system::System;
use wuji_types::{CheckoutRecord, FolderError, JoinAnswer, Oid, Settled};

use super::{
    checkout_resolve_move_refusal_report, checkout_resolve_refusal_report, checkout_resolve_report, with_not_replayed,
    ResolveOutcome,
};
use crate::folder::{move_folder_with_config, own_folder_gone};
use crate::join::{
    checkout_join_run, checkout_snapshot_ref, finish_pending_move, index_back_to_old_tip, moved_before,
    rewrite_record_to, RequestRun,
};
use crate::lock::wait_notice;
use crate::moot::note_recovered;
use crate::save::rewritten_base_line;
use crate::shell::ShellContext;
use crate::with_op_log;

const VERB: &str = "resolve";

pub(crate) fn run_checkout_resolve(context: &ShellContext, folder: &FolderContext, record: &CheckoutRecord) -> Report {
    let run = match checkout_join_run(context, folder, record, VERB) {
        Ok(run) => run,
        Err(report) => return report,
    };
    let snapshot_ref = match checkout_snapshot_ref(&run.target, VERB, |name| run.git.check_ref_format(name)) {
        Ok(name) => name,
        Err(report) => return report,
    };
    with_op_log(&run.git, &folder.common, |log| {
        note_recovered(locked_two_act_waiting(
            log,
            (&run.lock, run.own_lock.as_ref()),
            &run.key,
            context.join_wait(),
            &wait_notice,
            VERB,
            None,
            || act(&run, log, record, &snapshot_ref),
        ))
    })
    .unwrap_or_else(|report| report)
}

fn act<L: LogOps>(
    run: &RequestRun,
    log: &L,
    record: &CheckoutRecord,
    snapshot_ref: &str,
) -> Result<Report, Report> {
    let (branch, parent) = (branch_short_name(&record.branch), branch_short_name(&record.parent));
    let (git, folder) = (&run.git, &run.folder.toplevel);
    let (finished_move, finish_written) = finish_pending_move(run, log, VERB, &[], &|error| {
        snapshot_step_failure(VERB, &error, None, Holder::Checkout, Some(folder))
    })?;
    let taken = snapshot_folder(git, log, &System, &run.target, &run.settings.excludes, run.settings.cap_bytes)
        .map_err(|error| {
            let moved = moved_before(false, finish_written, &run.request_ref);
            snapshot_step_failure(VERB, &error, moved.as_deref(), Holder::Checkout, Some(folder))
        })?;
    let snapshot_written = finish_written || taken.written;
    let moved = moved_before(false, snapshot_written, &run.request_ref);
    let moved = moved.as_deref();
    let resolved = with_receipts(run.config, |receipts| {
        Join::new(git, log, &System).resolve_on_base(folder, &taken.tree, branch, receipts)
    });
    let Settled { answer: (answer, base), settled } =
        resolved.map_err(|error| checkout_resolve_refusal_report(&error, branch, parent, moved, Some(folder)))?;
    let mut rebase_lines = Vec::new();
    let not_replayed: &[Oid] = match &answer {
        JoinAnswer::Rebased { not_replayed, .. } => not_replayed,
        _ => &[],
    };
    let listed = |report: Report| with_not_replayed(report, not_replayed);
    if let JoinAnswer::Rebased { from, to, folder_tree, .. } = &answer {
        let done = format!("rebased: {branch} moved from {from} to {to}");
        let onto = base.as_ref().map(|resolved| recorded_base_of(&resolved.base));
        let line = onto.as_ref().map(|onto| rewritten_base_line(folder, &onto.base));
        let before = with_moved_first(moved, Vec::new());
        let written = rewrite_record_to(run, &System, VERB, Ok(onto), &before, Some(&done)).map_err(listed)?;
        rebase_lines.push(done.clone());
        rebase_lines.extend(line.filter(|_| written));
        move_folder_with_config(git, log, run.config, folder, from, to, folder_tree.as_ref(), branch, run.folders_wait)
            .map_err(|error| {
                let earlier = with_moved_first(moved, rebase_lines.clone());
                if let Some(gone) = own_folder_gone(VERB, &error, folder, earlier) {
                    return listed(gone);
                }
                let kept = (snapshot_ref, &taken.commit);
                let report = checkout_resolve_move_refusal_report(&error, parent, kept, vec![done], moved);
                listed(match (error, folder_tree) {
                    (FolderError::MoveRefused { .. }, Some(tree)) => {
                        index_back_to_old_tip(git, folder, from, tree, report)
                    }
                    _ => report,
                })
            })?;
    }
    let onto = read_base_of(&Folders::new(git, log, &System), &System, run.folder)
        .map_err(|error| {
            let earlier = with_moved_first(moved, rebase_lines);
            listed(with_settled(base_read_report(VERB, folder, earlier, error), &settled, parent))
        })?
        .base;
    let outcome = ResolveOutcome {
        request_ref: run.request_ref.clone(),
        finished_move,
        snapshot_ref: snapshot_ref.to_string(),
        snapshot_written,
        snapshot_commit: taken.commit,
        answer,
        kept_merge: None,
    };
    Ok(with_settled(checkout_resolve_report(&outcome, branch, parent, &onto), &settled, parent))
}
