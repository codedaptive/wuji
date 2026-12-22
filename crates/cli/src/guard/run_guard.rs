use std::path::Path;

use gitio::Git;

use super::{check_protect_names, guard_refs_for, parse_guard_args, run_guard_install, run_guard_status, GuardArgs};
use crate::args::{usage_report, GuardSub, UsageError};
use crate::report::{failure_report, Report};
use crate::shell::ShellContext;

const VERB: &str = "guard";

pub fn run_guard(context: &ShellContext, cwd: &Path) -> Report {
    let args = &context.args;
    let usage = |reason| usage_report(&UsageError { verb: Some(VERB.to_string()), reason, json: args.json });
    let GuardArgs { command, chain, protect } = match parse_guard_args(&args.rest) {
        Ok(parsed) => parsed,
        Err(reason) => return usage(reason),
    };
    let Some(config) = &context.config else {
        return failure_report(VERB, "no config for a verb that needs it; the shell loads it before guard runs");
    };
    if let Some(names) = &protect {
        if let Err(reason) = check_protect_names(names, &guard_refs_for(config), |r| {
            Git::new(cwd).check_ref_format(r).unwrap_or(false)
        }) {
            return usage(reason);
        }
    }
    match command {
        GuardSub::Install => run_guard_install(context, config, cwd, chain.as_deref(), protect.as_deref()),
        GuardSub::Status => run_guard_status(context, config, cwd),
    }
}
