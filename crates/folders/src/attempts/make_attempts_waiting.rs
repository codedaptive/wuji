use std::time::Duration;

use super::plan_attempts;
use crate::make::{checkout_made, make_or_refill, with_folders_lock, FolderError, FolderSetup};
use crate::plan::{attempt_path, request_branch, sparse_paths};
use crate::record::FolderRecord;

pub fn make_attempts_waiting(
    setup: &FolderSetup,
    zone: &str,
    request: &str,
    paths: &[String],
    n: u32,
    folders_wait: Duration,
) -> Result<Vec<FolderRecord>, FolderError> {
    let rb = request_branch(zone, request).map_err(FolderError::Plan)?;
    let cone = sparse_paths(paths, &[]).map_err(FolderError::Plan)?;
    let git = setup.git;
    let common = git.common_dir().map_err(FolderError::Git)?;
    let mut made = Vec::new();
    let refusal = with_folders_lock(git, &common, &format!("folders:attempts:{rb}"), folders_wait, setup.pids, || {
        let tip = git
            .read_ref(&format!("refs/heads/{rb}"))
            .map_err(FolderError::Git)?
            .ok_or_else(|| FolderError::RequestBranchMissing { branch: rb.clone() })?;
        for planned in plan_attempts(zone, request, &tip, &cone, n).map_err(FolderError::Plan)? {
            let attempt = FolderSetup {
                git,
                path: attempt_path(&setup.path, planned.k),
                floor_bytes: setup.floor_bytes,
                sweep: setup.sweep.clone(),
                disk: setup.disk,
                pids: setup.pids,
                actor: setup.actor.clone(),
            };
            match make_or_refill(&attempt, &common, planned.record, &[], &planned.branch, &tip) {
                Ok((_, folder)) => made.push((attempt.path, planned.branch, folder)),
                Err(error) => return Ok(Some(error)),
            }
        }
        Ok(None)
    })?;
    let mut records = Vec::with_capacity(made.len());
    for (path, branch, folder) in made {
        records.push(checkout_made(
            git, &common, &path, &folder, &format!("folder:make:{branch}"), folders_wait, setup.pids,
        )?);
    }
    match refusal {
        Some(error) => Err(error),
        None => Ok(records),
    }
}
