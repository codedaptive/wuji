//! run_chain: the repository's own hook `ccwuji guard-hook` runs after the guard, when guard.json names a chain. It
//! runs git and reads files, so it has no unit test; crates/cli/tests/guard_runs/guard_chain.rs covers it through the
//! binary: the chain run for an allowed reference-transaction and for another hook, never for a refused move, and
//! another hook with no chain exiting 0 with nothing printed. Git failing to read the chain or the worktree top is
//! not covered there.

use std::path::PathBuf;

use gitio::Git;
use land::{chain_file_runnable, decide_chained_hook, read_guard_chain, GuardVerdict};

use super::{guard_hook_report, run_chained_hook};
use crate::report::{failure_report, Report};

/// Runs the chain's `name` file (land::decide_chained_hook, against the worktree top) with `args` and `input`
/// (run_chained_hook). `verdict` is None for a hook that is not one of the guard's two, Some(Allow) after the guard
/// allowed. Nothing to run (no chain, no such file, not runnable, not a git hook's name) is the silent allow report.
/// guard.json's chain or the worktree top unreadable: failure_report (exit 5).
pub fn run_chain(
    git: &Git,
    name: &str,
    verdict: Option<&GuardVerdict>,
    args: &[String],
    input: Option<&[u8]>,
) -> Report {
    match chained_path(git, name, verdict) {
        Ok(Some(path)) => run_chained_hook(&path, args, input),
        Ok(None) => guard_hook_report(&GuardVerdict::Allow),
        Err(report) => report,
    }
}

fn chained_path(git: &Git, name: &str, verdict: Option<&GuardVerdict>) -> Result<Option<PathBuf>, Report> {
    let Some(chain) = read_guard_chain(git)
        .map_err(|_| failure_report("guard-hook", "the guard could not read the chain from guard.json"))?
    else {
        return Ok(None);
    };
    let top = git.toplevel().map_err(|_| failure_report("guard-hook", "git could not read the worktree top"))?;
    Ok(decide_chained_hook(name, verdict, Some(&chain), &top, chain_file_runnable))
}
