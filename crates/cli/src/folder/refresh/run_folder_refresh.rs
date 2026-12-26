use wuji_system::System;
use std::path::Path;

use folders::read_zone_merge;
use gitio::Git;
use verbs::args::{usage_report, UsageError};
use verbs::config::Config;
use verbs::context::{repository_error, repository_report};
use verbs::lock::locked_act_waiting;
use verbs::opkey::op_key;
use verbs::report::{failure_report, git_folder_gone, Report};
use wuji_api::{GitRefs, GitRepo};
use wuji_types::{GitError, LockName, PartnerName};

use crate::folder::{
    read_folder_at, refresh_folder_refusal, refresh_not_a_folder, refresh_onto_merge, refresh_plain,
    unknown_zone_report, zone_folder_paths, zone_merge_paths, RefreshFacts,
};
use crate::args::check_partner_names;
use crate::lock::wait_notice;
use crate::moot::note_recovered;
use crate::shell::ShellContext;
use crate::with_op_log;

const VERB: &str = "folder";

pub fn run_folder_refresh(
    context: &ShellContext,
    config: &Config,
    cwd: &Path,
    path: &Path,
    partners: &[String],
) -> Report {
    let git = Git::new(cwd).with_merge_rules(config.merge_rules());
    let common = match git.common_dir() {
        Ok(common) => common,
        Err(error) => return repository_report(VERB, &repository_error(cwd, error)),
    };
    let (folder, record) = match read_folder_at(&cwd.join(path), "refresh", refresh_not_a_folder) {
        Ok(read) => read,
        Err(report) => return report,
    };
    if let Some(report) = refresh_folder_refusal(&folder, &record) {
        return report;
    }
    let zone = record.zone.as_str();
    let Some(paths) = zone_folder_paths(config, zone) else {
        return unknown_zone_report(zone, config);
    };
    let names: Vec<PartnerName> =
        partners.iter().map(|name| PartnerName { zone: name.clone(), request: None }).collect();
    if let Err(reason) = check_partner_names(zone, &names) {
        return usage_report(&UsageError { verb: Some(VERB.to_string()), reason, json: context.args.json });
    }
    let merge_paths = match zone_merge_paths(config, zone, partners) {
        Ok(merge_paths) => merge_paths,
        Err(unknown) => return unknown_zone_report(&unknown, config),
    };
    let key = op_key(context.args.key.as_deref(), "folder-refresh", &folder, &[]);
    let lock = LockName::Join(zone.to_string());
    with_op_log(&git, &common, |log| {
        note_recovered(locked_act_waiting(log, &lock, &key, context.join_wait(), &wait_notice, VERB, None, || {
            let unchanged = format!("the zone folder {} is unchanged", folder.display());
            let unread = |what: String| failure_report(VERB, &format!("{what}; {unchanged}"));
            let unread_git = |error: &GitError, what: String| {
                git_folder_gone(VERB, error, &folder, Vec::new()).unwrap_or_else(|| unread(what))
            };
            let records =
                crate::read_local_op_log(&common).map_err(|_| unread("the op log could not be read".to_string()))?;
            let zone_ref = format!("refs/heads/zone/{zone}");
            let tip = match git.read_ref(&zone_ref) {
                Ok(Some(tip)) => tip,
                Ok(None) => return Err(unread(format!("{zone_ref} does not exist"))),
                Err(error) => return Err(unread_git(&error, format!("git could not read {zone_ref}"))),
            };
            let git_dir = git
                .git_dir(&folder)
                .map_err(|error| unread_git(&error, format!("git could not name its git dir: {error}")))?;
            let merge = read_zone_merge(&System, &git_dir).map_err(|error| unread(format!("its record: {error}")))?;
            let folders_wait = context.folders_wait;
            let facts =
                RefreshFacts { git: &git, folder: &folder, record: &record, records, tip, merge, folders_wait };
            match partners.is_empty() {
                true => refresh_plain(&facts, log, config, &paths, partners),
                false => refresh_onto_merge(&facts, log, config, &paths, &merge_paths, partners),
            }
        }))
    })
    .unwrap_or_else(|report| report)
}

