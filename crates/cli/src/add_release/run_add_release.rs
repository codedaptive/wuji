use std::path::Path;

use gitio::Git;
use verbs::args::{usage_report, UsageError, ADD_RELEASE_SPEC};
use verbs::report::{failure_report, Report};
use wuji_api::GitRepo;

use super::{add_release_report, parse_add_release_args, release_error_report, release_view_from, request_from_words};
use crate::guard::guard_refs_for;
use crate::shell::ShellContext;
use crate::with_op_log;

pub(crate) fn run_add_release(context: &ShellContext, cwd: &Path) -> Report {
    let verb = ADD_RELEASE_SPEC.name;
    let args = &context.args;
    let Some(config) = &context.config else {
        return failure_report(verb, "no config for a verb that needs it; the shell loads it before add-release runs");
    };
    let request = match parse_add_release_args(&args.rest) {
        Ok(words) => request_from_words(words, &context.actor),
        Err(reason) => return usage_report(&UsageError { verb: Some(verb.into()), reason, json: args.json }),
    };
    let git = Git::new(cwd);
    let common = match git.common_dir() {
        Ok(common) => common,
        Err(_) => return failure_report(verb, "git could not name the repository's common dir"),
    };
    let refs = match guard_refs_for(config, verb) {
        Ok(refs) => refs,
        Err(report) => return report,
    };
    with_op_log(&git, &common, |log| land::add_release(&git, log, &refs, &request)).map_or_else(
        |error| release_error_report(verb, &error),
        |answer| {
            let mut given = args.rest.clone();
            if args.json {
                given.push("--json".into());
            }
            add_release_report(&release_view_from(&answer, &context.actor, &refs.origin_branch, &given))
        },
    )
}
