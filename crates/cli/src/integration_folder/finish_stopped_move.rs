//! finish_stopped_move: the integration folder move a stopped land, back-out or publish left undone, finished by the
//! next of them under the land lock before its own land call, so a plain repeat after a kill is safe. A
//! refused move is finished by a repeat when the folder was cleared as the refusal says (paths moved out or put back
//! to the index copy, the index left as it is); a clear that resets the index to HEAD (the folder's HEAD is already
//! the branch's new commit) leaves no stall for the repeat to see, and the folder's files are then their owner's to
//! bring to HEAD, unreported.
//! No sibling test: it reads the op log and runs git and the folder move; last_integration_old_tests and
//! integration_move_stopped_tests cover its decisions, note_finished_move_tests the report line.
//! The integration tests crates/cli/tests/land_runs/land_flow/killed.rs and stopped.rs cover it through the ccwuji
//! binary in a throwaway repository (GIT_CONFIG_GLOBAL=/dev/null, GIT_CONFIG_NOSYSTEM=1):
//! - a kill after land's op and before the folder move, then a plain repeat of land, back-out (land answering
//!   NothingToBackOut) or publish (land answering NothingToPublish): the folder moves from the op's old value to the
//!   tip and the report's first line says so;
//! - a staged edit in the integration folder (its index at another tree): no move, the folder untouched, the verb
//!   goes on;
//! - no integration folder (no worktree on the integration branch): no move, the verb goes on;
//! - integration never moved by an op (no Done record moving it): no move, the verb goes on;
//! - an unmerged index in the integration folder: no move, the verb goes on;
//! - files with local changes in the way in the integration folder at a stopped move: exit 3 "folder-not-moved"
//!   listing the paths, integration not moved by that run, the folder unchanged; move them out (or put them back to
//!   the index copy), repeat: the move finishes and the verb goes on;
//! - the same after a verb's own move (land, back-out, publish OriginMoved) was refused: move them out, repeat: the
//!   finish moves the folder and the verb goes on (land's refusal names back-out and land again; a plain repeat
//!   still finishes it when the batch did not grow).

use std::path::Path;
use std::time::Duration;

use gitio::{Git, IndexTreeError};
use oplog::read_op_log;

use super::{
    integration_folder, integration_move_stopped, last_integration_old, move_integration_folder, FinishedMove,
    RefusedMoveNext,
};
use crate::config::Config;
use crate::report::{failure_report, Report};

#[allow(clippy::too_many_arguments, reason = "each input is a distinct fact of the move or landing")]
pub fn finish_stopped_move(
    git: &Git,
    config: &Config,
    common: &Path,
    verb: &str,
    integration_branch: &str,
    actor: &str,
    repeat: &str,
    folders_wait: Duration,
) -> Result<Option<FinishedMove>, Report> {
    let log = read_op_log(common).map_err(|_| failure_report(verb, "the op log could not be read"))?;
    let integration_ref = format!("refs/heads/{integration_branch}");
    let Some(tip) = git
        .read_ref(&integration_ref)
        .map_err(|_| failure_report(verb, &format!("git could not read {integration_ref}")))?
    else {
        return Ok(None);
    };
    let Some(old) = last_integration_old(&log.records, &integration_ref) else {
        return Ok(None);
    };
    let Some(folder) = integration_folder(git, integration_branch).map_err(|reason| failure_report(verb, &reason))?
    else {
        return Ok(None);
    };
    let index_tree = match git.index_tree(&folder) {
        Ok(tree) => Some(tree),
        Err(IndexTreeError::Unmerged { .. }) => None,
        Err(IndexTreeError::Git(_)) => {
            return Err(failure_report(verb, "git could not read the integration folder's index"));
        }
    };
    let old_tree = git
        .commit_info(&old)
        .map_err(|_| failure_report(verb, &format!("git could not read commit {old}")))?
        .tree;
    if !integration_move_stopped(index_tree.as_ref(), &old, &old_tree, &tip) {
        return Ok(None);
    }
    let done = format!(
        "{verb} stopped before its land call and moved nothing: integration is at {tip}, where an earlier run moved \
         it, and its folder is still at {old}"
    );
    let moved = move_integration_folder(
        git,
        config,
        verb,
        integration_branch,
        &old,
        &tip,
        actor,
        &done,
        repeat,
        RefusedMoveNext::Repeat,
        folders_wait,
    )?;
    Ok(moved.map(|folder| FinishedMove { folder, old, tip }))
}
