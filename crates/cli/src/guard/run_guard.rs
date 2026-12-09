//! run_guard: `ccwuji guard (install [--chain <hooks folder>] | status)`, the harness verb that installs Wuji's git
//! hooks and guard.json and says whether they are in place: its words read, then the sub-verb's runner.
//! No sibling test: it reaches git, the op log and land through its runners; parse_guard_args_tests covers
//! its words. The integration tests crates/cli/tests/guard_runs/run_guard_install_tests.rs and run_guard_status_tests.rs cover it
//! through the binary: no sub-verb and an unknown sub-verb exit 2 with guard's usage line as next, nothing written.
//! Integration tests to write (not written here): without a config, exit 2, next
//! ccwuji init (the shell's load_config).

use std::path::Path;

use super::{parse_guard_args, run_guard_install, run_guard_status};
use crate::args::{usage_report, GuardSub, UsageError};
use crate::report::{failure_report, Report};
use crate::shell::ShellContext;

const VERB: &str = "guard";

/// The words after the verb read by parse_guard_args (an Err is guard's usage report, exit 2, before the verb runs
/// git; a missing or unknown sub-verb never gets here, since parse_args answers it before the git floor); then
/// install's runner with the config the shell loaded and the --chain folder, or status's runner (parse_guard_args
/// refuses --chain after status).
pub fn run_guard(context: &ShellContext, cwd: &Path) -> Report {
    let args = &context.args;
    let (command, chain) = match parse_guard_args(&args.rest) {
        Ok(parsed) => parsed,
        Err(reason) => {
            return usage_report(&UsageError { verb: Some(VERB.to_string()), reason, json: args.json });
        }
    };
    let Some(config) = &context.config else {
        return failure_report(VERB, "no config for a verb that needs it; the shell loads it before guard runs");
    };
    match command {
        GuardSub::Install => run_guard_install(context, config, cwd, chain.as_deref()),
        GuardSub::Status => run_guard_status(context, config, cwd),
    }
}
