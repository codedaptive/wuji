use std::path::Path;
use std::time::Duration;

use wuji_api::{GitFolder, LogOps, Runner};
use wuji_types::{decide_group_run_end, Oid};

use super::{probe_outcome_of, BisectError, Probe, ProbeOutcome, TestCommand};

pub(crate) fn probe_commit<G: ?Sized + GitFolder, L: ?Sized + LogOps, R: ?Sized + Runner>(
    git: &G,
    log: &L,
    runner: &R,
    probe_root: &Path,
    commit: &Oid,
    command: &TestCommand,
    timeout: Duration,
) -> Result<Probe, BisectError> {
    let folder = probe_root.join(format!("wuji-bisect-{}", log.new_op_id()));
    git.worktree_add(&folder, commit, None).map_err(BisectError::Git)?;
    let outcome = run_in_folder(git, runner, commit, command, timeout, &folder);
    let removed = git.worktree_remove(&folder, true).map_err(BisectError::Git);
    let outcome = outcome?;
    removed?;
    Ok(Probe { commit: commit.clone(), outcome, folder })
}

fn run_in_folder<G: ?Sized + GitFolder, R: ?Sized + Runner>(
    git: &G,
    runner: &R,
    commit: &Oid,
    command: &TestCommand,
    timeout: Duration,
    folder: &Path,
) -> Result<ProbeOutcome, BisectError> {
    git.worktree_fill(folder).map_err(BisectError::Git)?;
    probe_outcome_of(decide_group_run_end(runner.run(&command.program, &command.args, folder, timeout)))
        .map_err(|error| BisectError::ProbeCouldNotRun { commit: commit.clone(), error })
}
