use wuji_api::{FileSystem, GitFolder, GitHistory, GitRefs, GitRepo, LogOps};
use wuji_types::ApplyOutcome;

use super::attempt_refs_left::attempt_refs_left;
use super::{attempt_teardowns, attempts_of, drop_op, drop_plan, orphan_attempts, Dropped};
use crate::make::{failed_op_refusal, FolderError, LockWait};
use crate::plan::request_branch;
use crate::teardown::{FolderLocks, apply_teardown_set_aside, name_set_aside, SetAside, Teardown};

#[allow(clippy::too_many_arguments)]
pub(crate) fn drop_with<G: GitRepo + GitRefs + GitHistory + GitFolder + ?Sized, L: LogOps>(
    git: &G,
    log: &L,
    fs: &dyn FileSystem,
    zone: &str,
    request: &str,
    saved: &[(u32, bool)],
    actor: &str,
    wait: LockWait<'_>,
) -> Result<(Vec<u32>, Vec<SetAside>), FolderError> {
    let rb = request_branch(zone, request).map_err(FolderError::Plan)?;
    let refs = git
        .list_refs(&format!("refs/heads/try/{zone}/{request}/"))
        .map_err(FolderError::Git)?;
    let worktrees = git.worktree_list().map_err(FolderError::Git)?;
    let attempts = attempts_of(zone, request, &refs, &worktrees);
    let orphans = orphan_attempts(zone, request, &refs, &worktrees);
    if attempts.is_empty() && orphans.is_empty() {
        return Ok((Vec::new(), Vec::new()));
    }
    let dropped = drop_plan(&attempts, &orphans, saved)?;
    let teardowns = name_set_aside(log, attempt_teardowns(git, fs, &worktrees, &dropped.remove)?);
    let aside = match dropped.delete.first() {
        Some((first, _)) => apply_drop(
            git,
            log,
            fs,
            &format!("refs/heads/{rb}"),
            first,
            &dropped,
            &teardowns,
            actor,
            FolderLocks { wait },
        )
        .map_err(|e| attempt_refs_left(e, &dropped.remove))?,
        None => Vec::new(),
    };
    let mut ks: Vec<u32> = attempts.iter().map(|a| a.k).collect();
    ks.sort_unstable();
    Ok((ks, aside))
}

#[allow(clippy::too_many_arguments)]
fn apply_drop<G: GitRepo + GitRefs + GitHistory + GitFolder + ?Sized, L: LogOps>(
    git: &G,
    log: &L,
    fs: &dyn FileSystem,
    request_ref: &str,
    first: &str,
    dropped: &Dropped,
    teardowns: &[Teardown],
    actor: &str,
    locks: FolderLocks<'_>,
) -> Result<Vec<SetAside>, FolderError> {
    let common = git.common_dir().map_err(FolderError::Git)?;
    let op = drop_op(log.new_op_id(), actor.to_string(), log.unix_now(), request_ref, dropped).map_err(FolderError::Git)?;
    let (valued, aside) = apply_teardown_set_aside(git, log, fs, &common, &op, &[], teardowns, &[], locks.wait)?;
    let failed = match valued.outcome {
        ApplyOutcome::Done(_) => return Ok(aside),
        ApplyOutcome::Failed(record) => Some(record),
        ApplyOutcome::Repeated(_) => None,
    };
    if let Some(err) = failed.as_ref().and_then(failed_op_refusal) {
        return Err(err);
    }
    Err(FolderError::RefMoved {
        refname: first.to_string(),
        at: git.read_ref(first).map_err(FolderError::Git)?,
    })
}
