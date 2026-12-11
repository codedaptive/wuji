//! run_stats: `ccwuji stats [--zone <zone>] [--since <when>]`, the read-only verb that counts how often requests
//! needed paths outside their own and sums the tokens the user's answers saved. run_stats_tests covers the --actor
//! and --key refusal and a bad --since, made before any read; stats_args_tests, since_cutoff_tests,
//! count_need_stats_tests, sum_savings_log_tests, tokens_saved_section_tests and stats_report_tests cover its other
//! decisions, and the integration test crates/cli/tests/status_need_runs/stats_tests.rs covers it whole: real
//! widenings counted with and without --zone, plain and --json, an unknown zone refused, an unreadable needs line
//! reported, the tokens-saved section over several periods, inside and outside a repository, and nothing written.

use std::path::Path;

use gitio::Git;
use oplog::{read_marked_log, unix_now, OpRecord};

use super::{
    count_need_stats, read_savings_log, since_cutoff, stats_args, stats_report, sum_savings_log, tokens_saved_section,
    NeedStats,
};
use crate::args::{usage_report, UsageError};
use crate::context::{repository_error, repository_report, ContextError};
use crate::folder::unknown_zone_report;
use crate::report::{failure_report, Report};
use crate::shell::{load_config, ShellContext};

/// --actor or --key is stats' usage, exit 2, before anything is read (SPEC-cli 05: stats is not log, which filters
/// by them; --actor is named when both are given). Then the words (stats_args) and the --since period
/// (since_cutoff); a bad one is stats' usage, exit 2. Then the repository's common dir from `cwd`. Outside a
/// repository the report is the tokens-saved section alone, and --zone there is stats' usage, exit 2; another git
/// failure is repository_report. Inside one, the config (load_config's refusal), the --zone (a zone the config does
/// not name is the unknown-zone refusal, exit 3), the op log and the needs log (unreadable: failure_report), and the
/// counts for that zone, or for every config zone in name order, before the section. No lock, no op, writes nothing.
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

/// The needs counts in the repository at `common`: for `zone`, or every config zone; a refusal is the report.
fn need_stats(git: &Git, common: &Path, zone: Option<String>) -> Result<NeedStats, Report> {
    let config = load_config("stats", common)?;
    let zones: Vec<String> = match zone {
        Some(zone) if !config.zones.contains_key(&zone) => {
            return Err(Report { verb: "stats".to_string(), ..unknown_zone_report(&zone, &config) });
        }
        Some(zone) => vec![zone],
        None => config.zones.keys().cloned().collect(),
    };
    let ops: Vec<OpRecord> = match read_marked_log(common) {
        Ok(log) => log.records.into_iter().map(|marked| marked.record).collect(),
        Err(error) => return Err(failure_report("stats", &error.to_string())),
    };
    let needs = folders::need_records(git).map_err(|error| failure_report("stats", &error.to_string()))?;
    Ok(count_need_stats(&ops, &needs, &zones))
}
