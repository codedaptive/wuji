//! run_chain: the repository's own hook `ccwuji guard-hook` runs after the guard, when guard.json names a chain. It
//! runs git and reads files, so it has no unit test; crates/cli/tests/guard_runs/guard_chain.rs covers it through the
//! binary: the chain run for an allowed reference-transaction and for another hook, never for a refused move, and
//! another hook with no chain exiting 0 with nothing printed. crates/cli/tests/guard_runs/guard_chain_bare.rs covers
//! the chain run in a bare store. bare_chain_top_tests covers where a bare store resolves a relative chain. Git
//! failing to read the chain, the worktree top or the worktree list is not covered.

use std::path::{Path, PathBuf};

use gitio::Git;
use land::{chain_file_runnable, decide_chained_hook, read_guard_chain, GuardVerdict};

use super::{bare_chain_top, guard_hook_report, run_chained_hook};
use crate::report::{failure_report, Report};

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
    let Some(chain) = read_guard_chain(git)
        .map_err(|_| failure_report("guard-hook", "the guard could not read the chain from guard.json"))?
    else {
        return Ok(None);
    };
    // land::resolve_chain ignores `top` for an absolute chain, so `common` stands in and nothing is read.
    let top = if Path::new(&chain).is_absolute() { common.to_path_buf() } else { chain_top(git, common)? };
    Ok(decide_chained_hook(name, verdict, Some(&chain), &top, chain_file_runnable))
}

/// The top of the worktree the hook runs in; when git cannot read one, the git dir if the store is bare.
fn chain_top(git: &Git, common: &Path) -> Result<PathBuf, Report> {
    let unreadable = || failure_report("guard-hook", "git could not read the worktree top");
    git.toplevel().or_else(|_| {
        let worktrees = git.worktree_list().map_err(|_| unreadable())?;
        bare_chain_top(&worktrees, common).ok_or_else(unreadable)
    })
}
