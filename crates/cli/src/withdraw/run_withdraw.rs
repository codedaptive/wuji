use std::path::Path;

use gitio::Git;
use oplog::KillPidProbe;
use wuji_system::System;
use wuji_types::LockName;

use super::{parse_withdraw_args, withdraw_report};
use crate::args::{usage_report, UsageError};
use crate::guard::guard_refs_for;
use crate::landing::withdraw_error_report;
use crate::lock::{locked_act, locked_pair_act};
use crate::opkey::op_key;
use crate::report::{failure_report, Report};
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
    let refs = guard_refs_for(config);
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
        match &request {
            None => locked_act(&git, &common, &LockName::Land, &key, &KillPidProbe, VERB, withdrawn),
            Some(_) => {
                let join = LockName::Join(zone.clone());
                locked_pair_act(&git, &common, &LockName::Land, &join, &key, context.join_wait(), VERB, withdrawn)
            }
        }
    })
    .unwrap_or_else(|report| report)
}
