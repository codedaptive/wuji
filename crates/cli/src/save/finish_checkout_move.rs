use folders::Folders;
use verbs::context::branch_short_name;
use verbs::report::{failure_report, Report};
use wuji_api::{FoldersOps, GitFolder, GitObjects, GitRefs, LogOps};
use wuji_system::System;
use wuji_types::{FolderError, IndexTreeError, ListedRecord, RecordedBase};

use super::{find_checkout_move, left_behind_report};
use crate::folder::move_folder_with_config;
use crate::integration_folder::integration_move_stopped;
use crate::join::{pending_base, PendingMove, RequestRun};
use crate::upkeep::folders_error_report;

pub(crate) fn finish_checkout_move<L: LogOps>(
    run: &RequestRun,
    log: &L,
    verb: &str,
) -> Result<Option<PendingMove>, Report> {
    let fail = |error: &dyn std::fmt::Display| failure_report(verb, &error.to_string());
    let (git, folder) = (&run.git, &run.folder.toplevel);
    let records = crate::read_local_valued_log(&run.folder.common).map_err(|error| fail(&error))?;
    let Some(tip) = git.read_ref(&run.request_ref).map_err(|error| fail(&error))? else {
        return Ok(None);
    };
    let Some(left) = find_checkout_move(&records, &run.request_ref, &tip) else {
        return Ok(None);
    };
    if let Some(base) = pending_base(&records, &left).map_err(|why| failure_report(verb, &why))? {
        rewrite_base(run, log, verb, &base)?;
    }
    let index_tree = match git.index_tree(folder) {
        Ok(tree) => Some(tree),
        Err(IndexTreeError::Unmerged { .. }) => None,
        Err(IndexTreeError::Git(error)) => return Err(fail(&error)),
    };
    let old_tree = git.commit_info(&left.old).map_err(|error| fail(&error))?.tree;
    if !integration_move_stopped(index_tree.as_ref(), &left.old, &old_tree, &tip) {
        return Ok(None);
    }
    let branch = branch_short_name(&run.request_ref);
    let folder_tree = left.folder_tree.as_ref();
    move_folder_with_config(git, log, run.config, folder, &left.old, &tip, folder_tree, branch, run.folders_wait)
        .map_err(|error| match error {
            FolderError::MoveRefused { paths, .. } => left_behind_report(verb, folder, branch, &paths),
            other => folders_error_report(verb, &other),
        })?;
    Ok(Some(left))
}

fn rewrite_base<L: LogOps>(run: &RequestRun, log: &L, verb: &str, base: &RecordedBase) -> Result<(), Report> {
    if matches!(&run.folder.record, ListedRecord::Checkout(record) if record.base == base.base) {
        return Ok(());
    }
    Folders::new(&run.git, log, &System)
        .rewrite_checkout_base(&run.folder.toplevel, &base.base)
        .map(drop)
        .map_err(|error| folders_error_report(verb, &error))
}
