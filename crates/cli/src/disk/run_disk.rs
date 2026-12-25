use std::path::Path;

use gitio::Git;
use wuji_api::{GitRepo, LogOps};
use wuji_system::System;
use wuji_types::FolderError;

use super::{disk_error_report, disk_report, read_folder_holds, split_skipped};
use crate::args::no_arguments_report;
use verbs::config::snapshot_settings_for;
use verbs::report::{failure_report, Report};
use crate::shell::ShellContext;
use crate::upkeep::{config_zones, no_zones_report};
use crate::with_op_log;

const VERB: &str = "disk";

const NO_BUILD_SWEEP: u64 = u64::MAX;

pub fn run_disk(context: &ShellContext, cwd: &Path) -> Report {
    let args = &context.args;
    if let Some(usage) = no_arguments_report(VERB, &args.rest, args.json) {
        return usage;
    }
    let Some(config) = &context.config else {
        return failure_report(VERB, "no config for a verb that needs it; the shell loads it before disk runs");
    };
    let Some(zones) = config_zones(config) else {
        return no_zones_report(VERB);
    };
    let git = Git::new(cwd);
    let common = match git.common_dir() {
        Ok(common) => common,
        Err(_) => return failure_report(VERB, "git could not name the repository's common dir"),
    };
    let now = with_op_log(&git, &common, |log| log.unix_now());
    let report = match folders::disk(&git, &System, now, NO_BUILD_SWEEP, &zones, &[], &context.protected) {
        Ok(report) => report,
        Err(error) => return disk_error_report(&error, cwd),
    };
    let settings = snapshot_settings_for(config);
    let reads = match report
        .folders
        .iter()
        .map(|folder| read_folder_holds(&git, folder, &settings, &context.actor))
        .collect::<Result<Vec<_>, FolderError>>()
    {
        Ok(reads) => reads,
        Err(error) => return disk_error_report(&error, cwd),
    };
    let (report, holds) = split_skipped(report, reads);
    disk_report(&report, &holds)
}
