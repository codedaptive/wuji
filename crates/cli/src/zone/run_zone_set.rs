use std::path::Path;

use gitio::Git;
use verbs::args::{usage_report, UsageError};
use verbs::config::{config_path, read_config, write_config};
use verbs::lock::locked_act_waiting;
use verbs::opkey::op_key;
use verbs::report::{failure_report, Report};
use wuji_api::GitRepo;
use wuji_system::System;
use wuji_types::LockName;

use super::{decide_zone_set, parse_zone_set_args, zone_set_refusal, zone_set_report, ZoneSetDecision};
use crate::lock::wait_notice;
use crate::moot::note_recovered;
use crate::shell::{config_refusal, missing_config_report, ShellContext};
use crate::with_op_log;

const VERB: &str = "zone";

pub fn run_zone_set(context: &ShellContext, cwd: &Path) -> Report {
    let args = &context.args;
    let usage = |reason| usage_report(&UsageError { verb: Some(VERB.to_string()), reason, json: args.json });
    let words = match parse_zone_set_args(&args.rest) {
        Ok(words) => words,
        Err(reason) => return usage(reason),
    };
    let git = Git::new(cwd);
    let common = match git.common_dir() {
        Ok(common) => common,
        Err(_) => return failure_report(VERB, "git could not name the repository's common dir"),
    };
    let key = op_key(args.key.as_deref(), VERB, &common, &[]);
    let locked = with_op_log(&git, &common, |log| {
        let wait = context.folders_wait;
        note_recovered(locked_act_waiting(log, &LockName::Folders, &key, wait, &wait_notice, VERB, None, || {
            let config = match read_config(&System, &common) {
                Ok(Some(config)) => config,
                Ok(None) => return Err(missing_config_report(VERB, &config_path(&common))),
                Err(error) => return Err(config_refusal(VERB, &error, &config_path(&common))),
            };
            match decide_zone_set(&config, &words) {
                ZoneSetDecision::Unknown => Err(zone_set_refusal(&words.zone, &config)),
                ZoneSetDecision::BadName => Err(usage(format!(
                    "--add: {:?} is not a valid zone name",
                    words.zone
                ))),
                ZoneSetDecision::Write { config, change } => {
                    write_config(&System, &common, config.as_ref()).map_err(|error| failure_report(VERB, &error.reason))?;
                    Ok(zone_set_report(&change, true))
                }
                ZoneSetDecision::AlreadySet(change) => Ok(zone_set_report(&change, false)),
            }
        }))
    });
    match locked {
        Ok(report) | Err(report) => report,
    }
}
