use wuji_system::System;
use std::path::Path;

use gitio::Git;
use oplog_files::unix_now;
use wuji_api::{GitRepo, LogOps};
use wuji_types::OpRecord;

use super::{
    count_need_stats, read_savings_log, since_cutoff, stats_args, stats_report, sum_savings_log, tokens_saved_section,
    NeedStats,
};
use verbs::args::{usage_report, UsageError};
use verbs::config::{config_path, load_config};
use verbs::context::{repository_error, repository_report, ContextError};
use crate::config_toml::read_merge_toml;
use crate::folder::unknown_zone_report;
use verbs::report::{failure_report, Report};
use crate::shell::ShellContext;
use crate::with_op_log;

pub fn run_stats(context: &ShellContext, cwd: &Path) -> Report {
    let args = &context.args;
    let usage = |reason: String| usage_report(&UsageError { verb: Some("stats".to_string()), reason, json: args.json });
    if let Some(flag) = match (&args.actor, &args.key) {
        (Some(_), _) => Some("--actor"),
        (None, Some(_)) => Some("--key"),
        (None, None) => None,
    } {
        return usage(format!("stats takes no {flag}: it counts every request (log filters by {flag})"));
    }
    let (zone, since) = match stats_args(&args.rest) {
        Ok(words) => words,
        Err(reason) => return usage(reason),
    };
    let since = match since_cutoff(since.as_deref(), unix_now()) {
        Ok(since) => since,
        Err(reason) => return usage(reason),
    };
    let section = || tokens_saved_section(&sum_savings_log(&read_savings_log(), since), since);
    let git = Git::new(cwd);
    let common = match git.common_dir().map_err(|error| repository_error(cwd, error)) {
        Ok(common) => common,
        Err(ContextError::NotARepository { .. }) if zone.is_some() => {
            return usage("--zone needs a repository: run stats inside one, or without --zone".to_string());
        }
        Err(ContextError::NotARepository { .. }) => return stats_report(None, section()),
        Err(error) => return repository_report("stats", &error),
    };
    match need_stats(&git, &common, zone) {
        Ok(stats) => stats_report(Some(&stats), section()),
        Err(report) => report,
    }
}

fn need_stats(git: &Git, common: &Path, zone: Option<String>) -> Result<NeedStats, Report> {
    let config = load_config(
        &System,
        "stats",
        common,
        &config_path(common).with_extension("toml"),
        read_merge_toml(common),
        None,
    )?;
    let zones: Vec<String> = match zone {
        Some(zone) if !config.zones.contains_key(&zone) => {
            return Err(Report { verb: "stats".to_string(), ..unknown_zone_report(&zone, &config) });
        }
        Some(zone) => vec![zone],
        None => config.zones.keys().cloned().collect(),
    };
    let ops: Vec<OpRecord> = match with_op_log(git, common, |log| log.read_marked_log()) {
        Ok(log) => log.records.into_iter().map(|marked| marked.record).collect(),
        Err(error) => return Err(failure_report("stats", &error.to_string())),
    };
    let needs = folders::need_records(git, &System).map_err(|error| failure_report("stats", &error.to_string()))?;
    Ok(count_need_stats(&ops, &needs, &zones))
}
