use std::path::{Path, PathBuf};

use gitio::Git;
use verbs::args::{usage_report, UsageError};
use verbs::config::{with_receipts, Config};
use verbs::lock::{locked_act, locked_zone};
use verbs::opkey::op_key;
use verbs::report::{failure_report, Report};
use verbs::zone_folder_move::{bring_or_leave, FollowedFolder, ZoneFolderOutcome};
use wuji_api::{GitRepo, LogOps};
use wuji_system::System;
use wuji_types::{LockName, OpRecord, Settled, ZoneRequests};

use super::{
    after_publish_error_report, after_publish_failure, after_publish_report, parse_after_publish_args, read_named_zones,
    refuse_published_squashes, split_paused_zones, with_zone_settled, write_zone_pauses,
};
use crate::guard::guard_refs_for;
use crate::lock::{wait_notice, FOLDERS_WAIT_DEFAULT};
use crate::moot::note_recovered;
use crate::shell::ShellContext;
use crate::with_op_log;

const VERB: &str = "after-publish";

pub fn run_after_publish(context: &ShellContext, cwd: &Path) -> Report {
    let args = &context.args;
    let Some(config) = &context.config else {
        return failure_report(
            VERB,
            "no config for a verb that needs it; the shell loads it before after-publish runs",
        );
    };
    let words = match parse_after_publish_args(&args.rest, args.dash_dash, config) {
        Ok(words) => words,
        Err(reason) => {
            return usage_report(&UsageError {
                verb: Some(VERB.to_string()),
                reason,
                json: args.json,
            });
        }
    };
    let git = Git::new(cwd).with_merge_rules(config.merge_rules());
    let common = match git.common_dir() {
        Ok(common) => common,
        Err(_) => return failure_report(VERB, "git could not name the repository's common dir"),
    };
    let refs = match guard_refs_for(config, VERB) {
        Ok(refs) => refs,
        Err(report) => return report,
    };
    let key = op_key(args.key.as_deref(), VERB, &common, &[]);
    let zones: Vec<String> = words.published.iter().chain(&words.moves).cloned().collect();
    with_op_log(&git, &common, |log| {
        let join = ::join::Join::new(&git, log, &System);
        let folders = ::folders::Folders::new(&git, log, &System);
        note_recovered(locked_act(log, &LockName::Land, &key, FOLDERS_WAIT_DEFAULT, &wait_notice, VERB, || {
            if zones.len() > 1 {
                let free: Vec<_> = zones
                    .iter()
                    .filter(|zone| {
                        log.lock_path(&LockName::Join((*zone).clone())).is_ok_and(|path| !path.exists())
                    })
                    .cloned()
                    .collect();
                split_paused_zones(&git, read_named_zones(&git, &free, None)?)?;
            }
            if words.published.is_none() {
                refuse_published_squashes(&git, &refs, &words.moves, &refs.integration_branch)?;
            }
            let mut held = Vec::new();
            let mut outcomes = Vec::new();
            let mut pauses = Vec::new();
            let mut settled = Vec::new();
            for zone in &zones {
                let holder = note_recovered(locked_zone(log, zone, &key, config.join_wait(), &wait_notice, || {
                    let named = read_named_zones(&git, std::slice::from_ref(zone), None)?;
                    let (mut free, found) = split_paused_zones(&git, named)?;
                    pauses.extend(found);
                    let Some(named) = free.pop() else { return Ok(()) };
                    let request = ZoneRequests { zone: named.zone, requests: named.requests };
                    let actor = &context.actor;
                    let (moved, replays) = with_receipts(config, |receipts| {
                        if words.published.as_ref() == Some(zone) {
                            land::after_publish_pausing(&git, log, &join, &refs, &request, &[], actor, receipts)
                        } else {
                            land::after_hotfix_pausing(&git, log, &join, &refs, &[request], actor, receipts)
                        }
                    })
                    .map_err(|error| after_publish_error_report(&error, &refs.integration_branch))?;
                    let records = crate::read_local_op_log(&common).map_err(|_| {
                        after_publish_failure(vec![format!(
                            "the op log could not be read after processing zone {zone}"
                        )])
                    })?;
                    for Settled { answer, settled: paths } in moved {
                        let folder = zone_folder(&git, &folders, config, &records, zone, named.folder.as_ref());
                        outcomes.push((answer, folder));
                        settled.push((zone.clone(), paths));
                    }
                    pauses.extend(write_zone_pauses(&git, &outcomes, replays));
                    Ok(())
                }))?;
                if let Some(holder) = holder {
                    held.push((zone.clone(), holder));
                }
            }
            held.sort_by(|a, b| a.0.cmp(&b.0));
            Ok(with_zone_settled(after_publish_report(&words, &outcomes, &held, &pauses), &settled))
        }))
    })
    .unwrap_or_else(|report| report)
}

fn zone_folder<F: wuji_api::FoldersOps>(
    git: &Git,
    folders: &F,
    config: &Config,
    records: &[OpRecord],
    zone: &str,
    folder: Option<&PathBuf>,
) -> FollowedFolder {
    match folder {
        None => FollowedFolder::Brought(ZoneFolderOutcome::NoFolder),
        Some(folder) => bring_or_leave(git, folders, &System, config, || Some(records), zone, folder),
    }
}
