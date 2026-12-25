use std::path::{Path, PathBuf};

use gitio::Git;
use land::read_guard_chain;
use wuji_api::{FileSystem, GitFolder, GitRepo};
use wuji_system::System;
use wuji_types::{decide_chained_hook, GuardVerdict};

use super::{bare_chain_top, guard_hook_report, run_chained_hook};
use verbs::report::{failure_report, Report};

/// Runs the chain's `name` file (land::decide_chained_hook) with `args` and `input` (run_chained_hook). A relative
/// chain resolves against the top of the worktree the hook runs in, or, in a bare store, against the git dir
/// `common` (bare_chain_top); an absolute chain is used as it is. `verdict` is None for a hook that is not one of the
/// guard's two, Some(Allow) after the guard allowed. Nothing to run (no chain, no such file, not runnable, not a git
/// hook's name) is the silent allow report. guard.json's chain, the worktree top (outside a bare store) or the
/// worktree list unreadable: failure_report (exit 5).
pub fn run_chain(
    git: &Git,
    common: &Path,
    name: &str,
    verdict: Option<&GuardVerdict>,
    args: &[String],
    input: Option<&[u8]>,
) -> Report {
    match chained_path(git, common, name, verdict) {
        Ok(Some(path)) => run_chained_hook(&path, args, input),
        Ok(None) => guard_hook_report(&GuardVerdict::Allow),
        Err(report) => report,
    }
}

fn chained_path(
    git: &Git,
    common: &Path,
    name: &str,
    verdict: Option<&GuardVerdict>,
) -> Result<Option<PathBuf>, Report> {
    let Some(chain) = read_guard_chain(git, &System)
        .map_err(|_| failure_report("guard-hook", "the guard could not read the chain from guard.json"))?
    else {
        return Ok(None);
    };
    let top = if Path::new(&chain).is_absolute() { common.to_path_buf() } else { chain_top(git, common)? };
    Ok(decide_chained_hook(name, verdict, Some(&chain), &top, |path: &Path| System.runnable(path)))
}

/// The top of the worktree the hook runs in; when git cannot read one, the git dir if the store is bare.
fn chain_top(git: &Git, common: &Path) -> Result<PathBuf, Report> {
    let unreadable = || failure_report("guard-hook", "git could not read the worktree top");
    git.toplevel().or_else(|_| {
        let worktrees = git.worktree_list().map_err(|_| unreadable())?;
        bare_chain_top(&worktrees, common).ok_or_else(unreadable)
    })
}
