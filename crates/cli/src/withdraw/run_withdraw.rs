use std::path::Path;

use gitio::Git;
use verbs::args::{usage_report, UsageError};
use verbs::lock::{locked_act, locked_pair_act};
use verbs::opkey::op_key;
use verbs::report::{failure_report, Report};
use wuji_api::GitRepo;
use wuji_system::System;
use wuji_types::LockName;

use super::{parse_withdraw_args, withdraw_report};
use crate::guard::guard_refs_for;
use crate::landing::withdraw_error_report;
use crate::lock::{wait_notice, FOLDERS_WAIT_DEFAULT};
use crate::moot::note_recovered;
use crate::shell::ShellContext;
use crate::with_op_log;

const VERB: &str = "withdraw";

pub fn run_withdraw(context: &ShellContext, cwd: &Path) -> Report {
    let args = &context.args;
    let Some(config) = &context.config else {
        return failure_report(VERB, "no config for a verb that needs it; the shell loads it before withdraw runs");
    };
    let (zone, request) = match parse_withdraw_args(&args.rest, config) {
        Ok(parsed) => parsed,
        Err(reason) => {
            return usage_report(&UsageError { verb: Some(VERB.to_string()), reason, json: args.json });
        }
    };
    let git = Git::new(cwd);
    let common = match git.common_dir() {
        Ok(common) => common,
        Err(_) => return failure_report(VERB, "git could not name the repository's common dir"),
    };
    let key = op_key(args.key.as_deref(), VERB, &common, &[]);
    let refs = match guard_refs_for(config, VERB) {
        Ok(refs) => refs,
        Err(report) => return report,
    };
    with_op_log(&git, &common, |log| {
        let withdrawn = || {
            let answer = match &request {
                None => land::withdraw(&git, log, &System, &refs, &zone, &context.actor),
                Some(request) => land::withdraw_request(&git, log, &System, &refs, &zone, request, &context.actor),
            };
            Ok(match answer {
                Ok(answer) => withdraw_report(&zone, request.as_deref(), &answer),
                Err(error) => withdraw_error_report(VERB, request.as_deref(), &error),
            })
        };
        note_recovered(match &request {
            None => locked_act(log, &LockName::Land, &key, FOLDERS_WAIT_DEFAULT, &wait_notice, VERB, withdrawn),
            Some(_) => {
                let (join, wait) = (LockName::Join(zone.clone()), context.join_wait());
                locked_pair_act(log, &LockName::Land, &join, &key, wait, &wait_notice, VERB, withdrawn)
            }
        })
    })
    .unwrap_or_else(|report| report)
}
