use std::path::Path;

use gitio::Git;
use land::{read_guard_file, GuardError};
use oplog::KillPidProbe;
use wuji_system::System;
use wuji_types::LockName;

use super::{guard_file_refusal, parse_promote_args, promote_error_report, promoted_report, VERB};
use crate::args::{usage_report, UsageError};
use crate::guard::guard_refs_for;
use crate::lock::locked_act;
use crate::opkey::op_key;
use crate::report::{failure_report, Report};
use crate::shell::ShellContext;
use crate::with_op_log;

pub(crate) fn run_promote(context: &ShellContext, cwd: &Path) -> Report {
    let args = &context.args;
    let Some(config) = &context.config else {
        return failure_report(VERB, "no config for a verb that needs it; the shell loads it before promote runs");
    };
    let (branch, commit) = match parse_promote_args(&args.rest) {
        Ok(words) => words,
        Err(reason) => return usage_report(&UsageError { verb: Some(VERB.into()), reason, json: args.json }),
    };
    let git = Git::new(cwd);
    let common = match git.common_dir() {
        Ok(common) => common,
        Err(_) => return failure_report(VERB, "git could not name the repository's common dir"),
    };
    let key = op_key(args.key.as_deref(), VERB, &common, &[]);
    with_op_log(&git, &common, |log| {
        locked_act(&git, &common, &LockName::Land, &key, &KillPidProbe, VERB, || {
            let file = match read_guard_file(&git, &System) {
                Ok(Some(file)) => file,
                Ok(None) => return Err(guard_file_refusal(&common, None)),
                Err(error @ GuardError::BadConfig { .. }) => return Err(guard_file_refusal(&common, Some(&error))),
                Err(_) => return Err(failure_report(VERB, "the guard config guard.json could not be read")),
            };
            land::promote(&git, log, &guard_refs_for(config), &file.protected, &branch, &commit, &context.actor)
                .map(|answer| promoted_report(&answer, &branch, &config.remote))
                .map_err(|error| promote_error_report(&error, &file, &config.remote, &branch, &commit))
        })
    })
    .unwrap_or_else(|report| report)
}
