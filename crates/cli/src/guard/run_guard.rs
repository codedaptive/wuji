
use std::path::Path;

use super::{parse_guard_args, run_guard_install, run_guard_status};
use crate::args::{usage_report, GuardSub, UsageError};
use crate::report::{failure_report, Report};
use crate::shell::ShellContext;

const VERB: &str = "guard";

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
