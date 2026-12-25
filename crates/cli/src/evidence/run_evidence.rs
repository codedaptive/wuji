use std::path::Path;

use super::{parse_evidence_args, run_evidence_add, run_evidence_list, EvidenceWords};
use verbs::args::{usage_report, UsageError};
use verbs::report::{failure_report, Report};
use crate::shell::ShellContext;

const VERB: &str = "evidence";

/// The words after the verb read by parse_evidence_args (an Err is evidence's usage report, exit 2, before the verb
/// runs git); then add's or list's runner with the config the shell loaded.
pub fn run_evidence(context: &ShellContext, cwd: &Path) -> Report {
    let args = &context.args;
    let words = match parse_evidence_args(&args.rest) {
        Ok(words) => words,
        Err(reason) => return usage_report(&UsageError { verb: Some(VERB.to_string()), reason, json: args.json }),
    };
    let Some(config) = &context.config else {
        return failure_report(VERB, "no config for a verb that needs it; the shell loads it before evidence runs");
    };
    match words {
        EvidenceWords::Add(words) => run_evidence_add(context, cwd, &words),
        EvidenceWords::List(target) => run_evidence_list(config, cwd, &target),
    }
}
