use std::path::Path;

use gitio::Git;

use super::{parse_releases_args, releases_report, releases_view_from, VERB};
use crate::add_release::release_error_report;
use crate::guard::guard_refs_for;
use crate::shell::ShellContext;
use verbs::args::{usage_report, UsageError};
use verbs::report::{failure_report, Report};

pub(crate) fn run_releases(context: &ShellContext, cwd: &Path) -> Report {
    let args = &context.args;
    let Some(config) = &context.config else {
        return failure_report(VERB, "no config for a verb that needs it; the shell loads it before releases runs");
    };
    if let Err(reason) = parse_releases_args(&args.rest) {
        return usage_report(&UsageError { verb: Some(VERB.into()), reason, json: args.json });
    }
    let refs = match guard_refs_for(config, VERB) {
        Ok(refs) => refs,
        Err(report) => return report,
    };
    land::releases(&Git::new(cwd), &refs).map_or_else(
        |error| release_error_report(VERB, &error),
        |answer| releases_report(&releases_view_from(&answer)),
    )
}
