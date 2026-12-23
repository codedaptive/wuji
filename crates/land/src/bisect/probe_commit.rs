use std::path::Path;
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::Duration;

use gitio::{Git, Oid};
use wuji_api::Runner;

use super::{probe_outcome_of, BisectError, Probe, ProbeOutcome, TestCommand};

/// The next probe folder's number. Process-wide, so probes run in parallel in one process never share a folder.
static NEXT_FOLDER: AtomicU64 = AtomicU64::new(0);

pub(crate) fn probe_commit(
    git: &Git,
    runner: &dyn Runner,
    commit: &Oid,
    command: &TestCommand,
    timeout: Duration,
) -> Result<Probe, BisectError> {
    let n = NEXT_FOLDER.fetch_add(1, Ordering::Relaxed);
    let folder = std::env::temp_dir().join(format!("wuji-bisect-{}-{n}", std::process::id()));
    git.worktree_add(&folder, commit, None).map_err(BisectError::Git)?;
    let outcome = run_in_folder(git, runner, commit, command, timeout, &folder);
    let removed = git.worktree_remove(&folder, true).map_err(BisectError::Git);
    let outcome = outcome?;
    removed?;
    Ok(Probe { commit: commit.clone(), outcome, folder })
}

fn run_in_folder(
    git: &Git,
    runner: &dyn Runner,
    commit: &Oid,
    command: &TestCommand,
    timeout: Duration,
    folder: &Path,
) -> Result<ProbeOutcome, BisectError> {
    git.worktree_fill(folder).map_err(BisectError::Git)?;
    probe_outcome_of(snapshot::run_in_group(runner, &command.program, &command.args, folder, timeout))
        .map_err(|error| BisectError::ProbeCouldNotRun { commit: commit.clone(), error })
}
