use folders::Folders;
use verbs::context::branch_short_name;
use verbs::report::{failure_report, git_folder_gone, Report};
use wuji_api::{FoldersOps, GitFolder, GitObjects, GitRefs, LogOps};
use wuji_system::System;
use wuji_types::{FolderError, GitError, IndexTreeError, ListedRecord, RecordedBase};

use super::{find_checkout_move, left_behind_report, rewritten_base_line};
use crate::folder::{move_folder_with_config, own_folder_gone};
use crate::integration_folder::integration_move_stopped;
use crate::join::{pending_base, PendingMove, RequestRun};
use crate::upkeep::{folders_error_report, own_folders_error_report};

pub(crate) fn finish_checkout_move<L: LogOps>(
    run: &RequestRun,
    log: &L,
    verb: &str,
    earlier: &[String],
) -> Result<Option<PendingMove>, Report> {
    let fail = |error: &dyn std::fmt::Display| failure_report(verb, &error.to_string());
    let (git, folder) = (&run.git, &run.folder.toplevel);
    let records = crate::read_local_valued_log(&run.folder.common).map_err(|error| fail(&error))?;
    let Some(tip) = git
        .read_ref(&run.request_ref)
        .map_err(|error| git_folder_gone(verb, &error, folder, earlier.to_vec()).unwrap_or_else(|| fail(&error)))?
    else {
        return Ok(None);
    };
    let Some(left) = find_checkout_move(&records, &run.request_ref, &tip) else {
        return Ok(None);
    };
    let mut earlier = earlier.to_vec();
    if let Some(base) = pending_base(&records, &left).map_err(|why| failure_report(verb, &why))? {
        if rewrite_base(run, log, verb, &earlier, &base)? {
            earlier.push(rewritten_base_line(folder, &base.base));
        }
    }
    let git_failed = |error: &GitError| {
        git_folder_gone(verb, error, folder, earlier.clone()).unwrap_or_else(|| fail(error))
    };
    let index_tree = match git.index_tree(folder) {
        Ok(tree) => Some(tree),
        Err(IndexTreeError::Unmerged { .. }) => None,
        Err(IndexTreeError::Git(error)) => return Err(git_failed(&error)),
    };
    let old_tree = git.commit_info(&left.old).map_err(|error| git_failed(&error))?.tree;
    if !integration_move_stopped(index_tree.as_ref(), &left.old, &old_tree, &tip) {
        return Ok(None);
    }
    let branch = branch_short_name(&run.request_ref);
    let folder_tree = left.folder_tree.as_ref();
    move_folder_with_config(git, log, run.config, folder, &left.old, &tip, folder_tree, branch, run.folders_wait)
        .map_err(|error| match error {
            FolderError::MoveRefused { paths, .. } => left_behind_report(verb, folder, branch, &paths),
            other => own_folder_gone(verb, &other, folder, earlier.clone())
                .unwrap_or_else(|| folders_error_report(verb, &other)),
        })?;
    Ok(Some(left))
}

fn rewrite_base<L: LogOps>(
    run: &RequestRun,
    log: &L,
    verb: &str,
    earlier: &[String],
    base: &RecordedBase,
) -> Result<bool, Report> {
    if matches!(&run.folder.record, ListedRecord::Checkout(record) if record.base == base.base) {
        return Ok(false);
    }
    Folders::new(&run.git, log, &System)
        .rewrite_checkout_base(&run.folder.toplevel, &base.base)
        .map(|_| true)
        .map_err(|error| own_folders_error_report(verb, &error, &run.folder.toplevel, earlier.to_vec()))
}
