use std::path::Path;

use gitio::Git;
use verbs::args::{usage_report, UsageError};
use verbs::lock::locked_act;
use verbs::opkey::op_key;
use verbs::report::{failure_report, Report};
use wuji_api::GitRepo;
use wuji_system::System;
use wuji_types::{BisectAnswer, LockName};

use super::{bisect_error_report, bisect_report, parse_bisect_args};
use crate::guard::guard_refs_for;
use crate::lock::{wait_notice, FOLDERS_WAIT_DEFAULT};
use crate::moot::note_recovered;
use crate::shell::ShellContext;
use crate::with_op_log;

const VERB: &str = "bisect";

pub fn run_bisect(context: &ShellContext, cwd: &Path) -> Report {
    let args = &context.args;
    let words = match parse_bisect_args(&args.rest, args.dash_dash) {
        Ok(words) => words,
        Err(reason) => {
            return usage_report(&UsageError { verb: Some(VERB.to_string()), reason, json: args.json });
        }
    };
    let Some(config) = &context.config else {
        return failure_report(VERB, "no config for a verb that needs it; the shell loads it before bisect runs");
    };
    let git = Git::new(cwd);
    let common = match git.common_dir() {
        Ok(common) => common,
        Err(_) => return failure_report(VERB, "git could not name the repository's common dir"),
    };
    let refs = match guard_refs_for(config, VERB) {
        Ok(refs) => refs,
        Err(report) => return report,
    };
    let key = op_key(args.key.as_deref(), VERB, &common, &[]);
    with_op_log(&git, &common, |log| {
        note_recovered(locked_act(log, &LockName::Land, &key, FOLDERS_WAIT_DEFAULT, &wait_notice, VERB, || {
            let (probe_root, command) = (std::env::temp_dir(), &words.command);
            let bisected =
                land::bisect(&git, log, &System, &probe_root, &refs, &words.last_pass, &words.failed, command, words.timeout);
            let report = match bisected {
                Ok(report) => report,
                Err(error) => return Ok(bisect_error_report(&error)),
            };
            let resolution = match &report.answer {
                BisectAnswer::Culprit(culprit) => match land::culprit_resolution(log, &culprit.commit) {
                    Ok(resolution) => resolution,
                    Err(error) => return Ok(bisect_error_report(&error)),
                },
                BisectAnswer::NotFound(_) => None,
            };
            Ok(bisect_report(&report, &words.last_pass, &words.failed, resolution.as_ref()))
        }))
    })
    .unwrap_or_else(|report| report)
}
