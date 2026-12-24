use wuji_api::{GitFolder, GitRefs, GitRepo, LogOps};

use super::{plan_attempts, AttemptsStopped};
use crate::make::{checkout_made, make_or_refill, with_folders_lock, FolderError, FolderSetup, LockWait};
use crate::plan::{attempt_path, request_branch, sparse_paths};
use crate::record::FolderRecord;

pub fn make_attempts_waiting<G: GitRepo + GitRefs + GitFolder + ?Sized, L: LogOps>(
    setup: &FolderSetup<'_, G>,
    log: &L,
    zone: &str,
    request: &str,
    paths: &[String],
    n: u32,
    wait: LockWait<'_>,
) -> Result<Vec<FolderRecord>, AttemptsStopped> {
    let rb = request_branch(zone, request).map_err(|e| stopped(FolderError::Plan(e), 0))?;
    let cone = sparse_paths(paths, &[]).map_err(|e| stopped(FolderError::Plan(e), 0))?;
    let git = setup.git;
    let mut made = Vec::new();
    let mut refusal = None;
    let locked = with_folders_lock(log, &format!("folders:attempts:{rb}"), wait, || {
        let mut work = || -> Result<(), FolderError> {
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
                    fs: setup.fs,
                    actor: setup.actor.clone(),
                };
                let folder = make_or_refill(&attempt, log, planned.record, &[], &planned.branch, &tip)?;
                made.push((planned.k, attempt.path, planned.branch, folder));
            }
            Ok(())
        };
        refusal = work().err();
        Ok(())
    });
    if let Err(error) = locked {
        refusal.get_or_insert(error);
    }
    let count = made_count(&made);
    let mut records = Vec::new();
    let mut checkouts = Vec::new();
    for (k, path, branch, folder) in made {
        match checkout_made(git, log, setup.fs, &path, &folder, &format!("folder:make:{branch}"), wait) {
            Ok(record) => records.push(record),
            Err(error) => checkouts.push((k, error)),
        }
    }
    if refusal.is_none() && checkouts.is_empty() {
        return Ok(records);
    }
    Err(AttemptsStopped { refusal, checkouts, made: count })
}

fn stopped(refusal: FolderError, made: u32) -> AttemptsStopped {
    AttemptsStopped { refusal: Some(refusal), checkouts: vec![], made }
}

fn made_count<P, B, F>(made: &[(u32, P, B, F)]) -> u32 {
    made.last().map_or(0, |(k, ..)| *k)
}
