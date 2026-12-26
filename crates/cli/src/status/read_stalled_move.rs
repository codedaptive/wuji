use gitio::Git;
use ::join::paused_join;
use oplog_files::unix_now;
use wuji_api::read_ref_value;
use wuji_api::{GitFolder, GitObjects, GitRefs, LogOps};
use wuji_system::System;
use wuji_types::{
    decide_recovery, recovery_close_valued, GitError, IndexTreeError, MarkedRecord, OplogError, ValuedRecord,
};

use super::{move_stalled, recovered_records};
use verbs::context::FolderContext;
use crate::join::{find_pending_move, finished_by_paused_join, PendingMove};
use crate::with_op_log;
use verbs::report::{failure_report, own_git_failure, Report};

pub fn read_stalled_move(
    git: &Git,
    folder: &FolderContext,
    request_ref: &str,
    verb: &str,
) -> Result<Option<PendingMove>, Report> {
    let fail = |error: &dyn std::fmt::Display| failure_report(verb, &error.to_string());
    let git_fail =
        |error: &GitError| own_git_failure(verb, error, Some(folder.toplevel.as_path()), &error.to_string());
    let log = with_op_log(git, &folder.common, |log| log.read_marked_log()).map_err(|error| fail(&error))?;
    let view = recovered_records(&log.records, |intent| close_in_memory(git, intent)).map_err(|error| fail(&error))?;
    let branch_at = git.read_ref(request_ref).map_err(|error| git_fail(&error))?;
    let Some(pending) = find_pending_move(&view, request_ref, branch_at.as_ref()) else {
        return Ok(None);
    };
    let paused = paused_join(&System, &folder.git_dir).map_err(|error| fail(&error))?;
    if finished_by_paused_join(paused.as_ref(), &pending) {
        return Ok(None);
    }
    let old_tree = git.commit_info(&pending.old).map_err(|error| git_fail(&error))?.tree;
    let new_tree = git.commit_info(&pending.new).map_err(|error| git_fail(&error))?.tree;
    let index_tree = match git.index_tree(&folder.toplevel) {
        Ok(tree) => Some(tree),
        Err(IndexTreeError::Unmerged { .. }) => None,
        Err(IndexTreeError::Git(error)) => return Err(git_fail(&error)),
    };
    Ok(move_stalled(index_tree.as_ref(), &old_tree, pending.folder_tree.as_ref(), &new_tree).then_some(pending))
}

/// The record recover would append for `intent`: each move's ref read, decide_recovery, recovery_close_valued with
/// the intent's values. Mixed, which recover refuses and leaves open, is None.
fn close_in_memory(git: &Git, intent: &MarkedRecord) -> Result<Option<ValuedRecord>, OplogError> {
    let refs = intent
        .record
        .moves
        .iter()
        .map(|m| Ok((m.clone(), read_ref_value(git, &m.refname)?)))
        .collect::<Result<Vec<_>, OplogError>>()?;
    let valued = ValuedRecord { record: intent.record.clone(), values: intent.values.clone() };
    match recovery_close_valued(&valued, decide_recovery(&refs), unix_now()) {
        Ok(record) => Ok(Some(record)),
        Err(OplogError::Mixed { .. }) => Ok(None),
        Err(error) => Err(error),
    }
}
