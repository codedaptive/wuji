use std::path::Path;

use gitio::Git;
use oplog::KillPidProbe;
use wuji_types::LockName;

use super::{decide_zone_set, parse_zone_set_args, zone_set_refusal, zone_set_report, ZoneSetDecision};
use crate::args::{usage_report, UsageError};
use crate::config::{config_path, read_config, write_config};
use crate::lock::locked_act_waiting;
use crate::opkey::op_key;
use crate::report::{failure_report, Report};
use crate::shell::{config_refusal, missing_config_report, ShellContext};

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
    let locked = locked_act_waiting(
        &git,
        &common,
        &LockName::Folders,
        &key,
        context.folders_wait,
        &KillPidProbe,
        VERB,
        None,
        || {
            let config = match read_config(&common) {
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
                    write_config(&common, config.as_ref()).map_err(|error| failure_report(VERB, &error.reason))?;
                    Ok(zone_set_report(&change, true))
                }
                ZoneSetDecision::AlreadySet(change) => Ok(zone_set_report(&change, false)),
            }
        },
    );
    match locked {
        Ok(report) | Err(report) => report,
    }
}
