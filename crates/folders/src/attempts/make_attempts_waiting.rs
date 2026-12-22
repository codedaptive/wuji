use std::time::Duration;

use super::{plan_attempts, AttemptsStopped};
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
) -> Result<Vec<FolderRecord>, AttemptsStopped> {
    let rb = request_branch(zone, request).map_err(|e| stopped(FolderError::Plan(e)))?;
    let cone = sparse_paths(paths, &[]).map_err(|e| stopped(FolderError::Plan(e)))?;
    let git = setup.git;
    let common = git.common_dir().map_err(|e| stopped(FolderError::Git(e)))?;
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
                Ok(folder) => made.push((planned.k, attempt.path, planned.branch, folder)),
                Err(error) => return Ok(Some(error)),
            }
        }
        Ok(None)
    }).map_err(stopped)?;
    let results = made.into_iter().map(|(k, path, branch, folder)| {
        checkout_made(git, &common, &path, &folder, &format!("folder:make:{branch}"), folders_wait, setup.pids)
            .map_err(|error| (k, error))
    });
    match refusal {
        Some(refusal) => Err(AttemptsStopped {
            refusal,
            checkouts: results.filter_map(Result::err).collect(),
        }),
        None => results.map(|result| result.map_err(|(_, error)| stopped(error))).collect(),
    }
}

fn stopped(refusal: FolderError) -> AttemptsStopped {
    AttemptsStopped { refusal, checkouts: vec![] }
}
