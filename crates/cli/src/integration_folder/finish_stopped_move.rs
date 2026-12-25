use std::path::Path;
use std::time::Duration;

use gitio::Git;
use wuji_api::{GitFolder, GitObjects, GitRefs};
use wuji_types::IndexTreeError;

use super::{
    integration_folder, integration_move_stopped, last_integration_old, move_integration_folder, FinishedMove,
    RefusedMoveNext,
};
use verbs::config::Config;
use verbs::report::{failure_report, Report};

#[allow(clippy::too_many_arguments, reason = "each input is a distinct fact of the move or landing")]
pub fn finish_stopped_move<L: wuji_api::LogOps>(
    git: &Git,
    log: &L,
    config: &Config,
    common: &Path,
    verb: &str,
    integration_branch: &str,
    actor: &str,
    repeat: &str,
    folders_wait: Duration,
) -> Result<Option<FinishedMove>, Report> {
    let history = crate::read_local_op_log(common).map_err(|_| failure_report(verb, "the op log could not be read"))?;
    let integration_ref = format!("refs/heads/{integration_branch}");
    let Some(tip) = git
        .read_ref(&integration_ref)
        .map_err(|_| failure_report(verb, &format!("git could not read {integration_ref}")))?
    else {
        return Ok(None);
    };
    let Some(old) = last_integration_old(&history, &integration_ref) else {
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
        log,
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
