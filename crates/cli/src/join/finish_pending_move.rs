use ::join::paused_join;
use snapshot::snapshot_folder;
use wuji_api::{GitFolder, GitObjects, LogOps};
use wuji_system::System;
use wuji_types::{FolderError, GitError, IndexTreeError, SnapshotError, SnapshotTarget};

use super::follow_index::follow_index;
use super::index_back_tree::index_back_tree;
use super::{
    checkout_move_refusal_report, finished_by_paused_join, index_back_to_old_tip, move_refusal_report, moved_before,
    read_pending_move, rewrite_record_to, MoveCause, PendingMove, RequestRun,
};
use crate::folder::{move_folder_with_config, own_folder_gone};
use crate::save::{finish_checkout_move, rewritten_base_line};
use verbs::report::{
    failure_report, git_folder_gone, index_not_set_lines, snapshot_git_error, with_moved_first, Holder, Report,
};

const UNDO: &str = "undo";

pub fn finish_pending_move<L: LogOps>(
    run: &RequestRun,
    log: &L,
    verb: &str,
    on_snapshot_error: &dyn Fn(SnapshotError) -> Report,
) -> Result<(Option<PendingMove>, bool), Report> {
    let found =
        read_pending_move(&run.git, &run.folder.common, &run.request_ref).map_err(|why| failure_report(verb, &why))?;
    let Some((pending, base)) = found else {
        return match &run.target {
            SnapshotTarget::Request { .. } => Ok((None, false)),
            SnapshotTarget::Checkout { .. } => Ok((finish_checkout_move(run, log, verb)?, false)),
        };
    };
    let paused = paused_join(&System, &run.folder.git_dir).map_err(|error| failure_report(verb, &error.to_string()))?;
    let finished = finished_by_paused_join(paused.as_ref(), &pending);
    if matches!(pending.cause, MoveCause::Absorb | MoveCause::UndoAbsorb) {
        if !finished {
            follow_index(run, verb, &pending)?;
        }
        return Ok((Some(pending), false));
    }
    let folder = &run.folder.toplevel;
    let line = base.as_ref().ok().and_then(Option::as_ref).map(|base| rewritten_base_line(folder, &base.base));
    let rewritten = if rewrite_record_to(run, verb, base, None, None)? { line } else { None };
    if finished || moved_already(run, verb, &pending, rewritten.as_deref())? {
        return Ok((Some(pending), false));
    }
    let (SnapshotTarget::Request { actor, .. } | SnapshotTarget::Checkout { actor, .. }) = &run.target;
    let (excludes, cap) = (&run.settings.excludes, run.settings.cap_bytes);
    let taken = snapshot_folder(&run.git, log, &System, &run.target, excludes, cap).map_err(|error| {
        rewritten
            .as_ref()
            .zip(snapshot_git_error(&error))
            .and_then(|(line, git)| {
                let earlier = [line.clone()].into_iter().chain(index_not_set_lines(&error)).collect();
                git_folder_gone(verb, git, folder, earlier)
            })
            .unwrap_or_else(|| on_snapshot_error(error))
    })?;
    move_folder_with_config(
        &run.git,
        log,
        run.config,
        folder,
        &pending.old,
        &pending.new,
        pending.folder_tree.as_ref(),
        actor,
        run.folders_wait,
    )
    .map_err(|error| {
        let moved = moved_before(false, taken.written && verb != UNDO, &run.request_ref);
        let earlier = rewritten.into_iter().chain(moved.clone()).collect();
        if let Some(gone) = own_folder_gone(verb, &error, folder, earlier) {
            return gone;
        }
        let report = match &run.target {
            SnapshotTarget::Request { .. } => Report {
                verb: verb.to_string(),
                ..move_refusal_report(&error, Vec::new(), moved.as_deref(), Holder::Request)
            },
            SnapshotTarget::Checkout { .. } => {
                checkout_move_refusal_report(verb, &error, Vec::new(), moved.as_deref())
            }
        };
        match error {
            FolderError::MoveRefused { .. } => match index_back_tree(&pending, paused.as_ref()) {
                Some(tree) => index_back_to_old_tip(&run.git, folder, &pending.old, tree, report),
                None => report,
            },
            _ => report,
        }
    })?;
    Ok((Some(pending), taken.written))
}

fn moved_already(
    run: &RequestRun,
    verb: &str,
    pending: &PendingMove,
    rewritten: Option<&str>,
) -> Result<bool, Report> {
    let folder = &run.folder.toplevel;
    let git_failed = |error: GitError| {
        git_folder_gone(verb, &error, folder, with_moved_first(rewritten, Vec::new()))
            .unwrap_or_else(|| failure_report(verb, &error.to_string()))
    };
    match run.git.index_tree(folder) {
        Ok(index) => Ok(index == run.git.commit_info(&pending.new).map_err(git_failed)?.tree),
        Err(IndexTreeError::Unmerged { .. }) => Ok(false),
        Err(IndexTreeError::Git(error)) => Err(git_failed(error)),
    }
}
