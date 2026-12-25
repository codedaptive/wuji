use std::path::{Path, PathBuf};

use gitio::Git;
use land::read_guard_chain;
use wuji_api::{FileSystem, GitFolder, GitRepo};
use wuji_system::System;
use wuji_types::{chain_base, decide_chained_hook, GuardVerdict};

use super::{guard_hook_report, run_chained_hook};
use verbs::report::{failure_report, Report};

pub fn run_chain(
    git: &Git,
    cwd: &Path,
    common: &Path,
    name: &str,
    verdict: Option<&GuardVerdict>,
    args: &[String],
    input: Option<&[u8]>,
) -> Report {
    match chained_path(git, cwd, common, name, verdict) {
        Ok(Some(path)) => run_chained_hook(&path, args, input),
        Ok(None) => guard_hook_report(&GuardVerdict::Allow),
        Err(report) => report,
    }
}

fn chained_path(
    git: &Git,
    cwd: &Path,
    common: &Path,
    name: &str,
    verdict: Option<&GuardVerdict>,
) -> Result<Option<PathBuf>, Report> {
    let Some(chain) = read_guard_chain(git, &System)
        .map_err(|_| failure_report("guard-hook", "the guard could not read the chain from guard.json"))?
    else {
        return Ok(None);
    };
    let top = chain_base(
        &chain,
        || git.toplevel(),
        || git.worktree_list(),
        || git.git_dir(cwd),
        || Ok(common.to_path_buf()),
        |path| System.realpath_forgiving(path),
    )
    .map_err(|_| failure_report("guard-hook", "git could not read the worktree top"))?
    .unwrap_or_else(|| common.to_path_buf());
    Ok(decide_chained_hook(name, verdict, Some(&chain), &top, |path: &Path| System.runnable(path)))
}
