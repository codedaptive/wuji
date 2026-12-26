use std::iter::once;
use std::path::Path;

use crate::folder::{
    first_unknown_zone, new_usage_report, parse_folder_args, request_folder_paths, run_folder_attempts,
    run_folder_drop, run_folder_keep, run_folder_narrow, run_folder_new, run_folder_refresh, run_folder_release,
    run_folder_remove, run_folder_request, run_folder_widen, run_folder_zone, unknown_zone_report, zone_folder_paths,
    FolderCommand,
};
use verbs::args::{usage_report, UsageError};
use verbs::report::{failure_report, Report};
use crate::shell::ShellContext;

const VERB: &str = "folder";

pub fn run_folder(context: &ShellContext, cwd: &Path) -> Report {
    let args = &context.args;
    let command = match parse_folder_args(&args.rest) {
        Ok(command) => command,
        Err(reason) if args.rest.first().is_some_and(|sub| sub == "new") => return new_usage_report(reason),
        Err(reason) => {
            return usage_report(&UsageError { verb: Some(VERB.to_string()), reason, json: args.json });
        }
    };
    let Some(config) = &context.config else {
        return failure_report(VERB, "no config for a verb that needs it; the shell loads it before folder runs");
    };
    match command {
        FolderCommand::New { path, parent, branch, paths } => {
            run_folder_new(context, config, cwd, &path, &parent, &branch, &paths)
        }
        FolderCommand::Zone { zone, path, start } => match zone_folder_paths(config, &zone) {
            Some(paths) => run_folder_zone(context, config, cwd, &zone, &path, start.as_deref(), &paths),
            None => unknown_zone_report(&zone, config),
        },
        FolderCommand::Restart { zone, start } => match zone_folder_paths(config, &zone) {
            Some(paths) => super::run_folder_restart::run_folder_restart(context, config, cwd, &zone, &start, &paths),
            None => unknown_zone_report(&zone, config),
        },
        FolderCommand::Request { zone, request, path, paths, partners } => {
            let zones = once(zone.as_str()).chain(partners.iter().map(|partner| partner.name.zone.as_str()));
            if let Some(unknown) = first_unknown_zone(config, zones) {
                return unknown_zone_report(unknown, config);
            }
            let paths = request_folder_paths(&paths, config);
            run_folder_request(context, config, cwd, &zone, &request, &path, &paths, &partners)
        }
        FolderCommand::Remove { path, drop, force } => run_folder_remove(context, config, cwd, &path, drop, force),
        FolderCommand::Refresh { path, partners } => {
            if let Some(unknown) = first_unknown_zone(config, partners.iter().map(String::as_str)) {
                return unknown_zone_report(unknown, config);
            }
            run_folder_refresh(context, config, cwd, &path, &partners)
        }
        FolderCommand::Release { path } => run_folder_release(context, config, cwd, &path),
        FolderCommand::Widen { path, paths } => run_folder_widen(context, cwd, &path, &paths),
        FolderCommand::Narrow { path } => run_folder_narrow(context, config, cwd, &path),
        FolderCommand::Attempts { n, dir } => run_folder_attempts(context, config, cwd, n, &dir),
        FolderCommand::Keep { k } => run_folder_keep(context, config, cwd, k),
        FolderCommand::Drop => run_folder_drop(context, config, cwd),
    }
}
