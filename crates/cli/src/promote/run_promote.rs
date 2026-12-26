use std::path::Path;

use gitio::Git;
use land::read_guard_file;
use verbs::args::{usage_report, UsageError};
use verbs::lock::locked_act;
use verbs::opkey::op_key;
use verbs::report::{failure_report, Report};
use wuji_api::GitRepo;
use wuji_system::System;
use wuji_types::{GuardError, LockName};

use super::{guard_file_refusal, parse_promote_args, promote_error_report, promoted_report, VERB};
use crate::guard::guard_refs_for;
use crate::lock::{wait_notice, FOLDERS_WAIT_DEFAULT};
use crate::moot::note_recovered;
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
    let refs = match guard_refs_for(config, VERB) {
        Ok(refs) => refs,
        Err(report) => return report,
    };
    let key = op_key(args.key.as_deref(), VERB, &common, &[]);
    with_op_log(&git, &common, |log| {
        note_recovered(locked_act(log, &LockName::Land, &key, FOLDERS_WAIT_DEFAULT, &wait_notice, VERB, || {
            let file = match read_guard_file(&git, &System) {
                Ok(Some(file)) => file,
                Ok(None) => return Err(guard_file_refusal(&common, None)),
                Err(error @ GuardError::BadConfig { .. }) => return Err(guard_file_refusal(&common, Some(&error))),
                Err(_) => return Err(failure_report(VERB, "the guard config guard.json could not be read")),
            };
            land::promote(&git, log, &refs, &file.protected, &branch, &commit, &context.actor)
                .map(|answer| promoted_report(&answer, &branch, &refs.remote))
                .map_err(|error| promote_error_report(&error, &file, &refs.remote, &branch, &commit))
        }))
    })
    .unwrap_or_else(|report| report)
}
