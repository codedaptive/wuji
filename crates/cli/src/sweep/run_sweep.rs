use std::path::Path;

use gitio::Git;
use verbs::args::{usage_report, UsageError};
use verbs::lock::locked_act_waiting;
use verbs::opkey::op_key;
use verbs::report::{failure_report, Report};
use wuji_api::{GitRepo, LogOps};
use wuji_system::System;
use wuji_types::LockName;

use super::{
    parse_sweep_args, sweep_build_failure_report, sweep_report, sweep_set_aside_failure_report, sweep_unreleased_report,
};
use crate::lock::{folder_wait, wait_notice};
use crate::moot::note_recovered;
use crate::shell::ShellContext;
use crate::upkeep::{config_zones, folders_error_report, no_zones_report};
use crate::with_op_log;

const VERB: &str = "sweep";

pub fn run_sweep(context: &ShellContext, cwd: &Path) -> Report {
    let args = &context.args;
    let words = match parse_sweep_args(&args.rest, args.dash_dash) {
        Ok(words) => words,
        Err(reason) => {
            return usage_report(&UsageError { verb: Some(VERB.to_string()), reason, json: args.json });
        }
    };
    let Some(config) = &context.config else {
        return failure_report(VERB, "no config for a verb that needs it; the shell loads it before sweep runs");
    };
    let Some(zones) = config_zones(config) else {
        return no_zones_report(VERB);
    };
    let git = Git::new(cwd);
    let common = match git.common_dir() {
        Ok(common) => common,
        Err(_) => return failure_report(VERB, "git could not name the repository's common dir"),
    };
    let key = op_key(args.key.as_deref(), VERB, &common, &[]);
    with_op_log(&git, &common, |log| {
        let mut done = None;
        let locked = note_recovered(locked_act_waiting(
            log,
            &LockName::Folders,
            &key,
            context.folders_wait,
            &wait_notice,
            VERB,
            None,
            || {
                let swept = folders::sweep_refs(
                    &git,
                    log,
                    &System,
                    &context.actor,
                    &zones,
                    &words.refs,
                    &context.protected,
                    folder_wait(context.folders_wait),
                )
                .map_err(|error| folders_error_report(VERB, &error))?;
                let build = match words.idle_days {
                    Some(days) => Some(
                        folders::sweep_build(&git, &System, log.unix_now(), days)
                            .map_err(|error| sweep_build_failure_report(&swept.deleted, &error))?,
                    ),
                    None => None,
                };
                done = Some((swept.clone(), build.clone()));
                Ok((swept, build))
            },
        ));
        match (locked, done) {
            (Ok((swept, build)), _) => match folders::sweep_set_aside(&git, log, &System) {
                Ok(aside) => sweep_report(&swept, build.as_ref(), &aside),
                Err(error) => sweep_set_aside_failure_report(&swept, build.as_ref(), &error),
            },
            (Err(release), Some((swept, build))) => sweep_unreleased_report(&swept, build.as_ref(), release),
            (Err(report), None) => report,
        }
    })
}
