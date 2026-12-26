use std::path::Path;

use gitio::Git;
use wuji_api::GitRefs;

use super::{
    check_protect_names, guard_refs_for, parse_guard_args, protect_names_report, run_guard_install,
    run_guard_status, GuardArgs,
};
use crate::args::GuardSub;
use verbs::args::{usage_report, UsageError};
use verbs::report::{failure_report, Report};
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
        let refs = match guard_refs_for(config, VERB) {
            Ok(refs) => refs,
            Err(report) => return report,
        };
        if let Some(report) = protect_names_report(
            check_protect_names(names, &refs, |r| Git::new(cwd).check_ref_format(r)),
            VERB,
            args.json,
        ) {
            return report;
        }
    }
    match command {
        GuardSub::Install => run_guard_install(context, config, cwd, chain.as_deref(), protect.as_deref()),
        GuardSub::Status => run_guard_status(context, config, cwd),
    }
}
