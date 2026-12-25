use std::path::{Path, PathBuf};

use gitio::Git;
use land::ZoneRequests;
use oplog::{read_op_log, KillPidProbe};
use wuji_system::System;
use wuji_types::{LockName, OpRecord, Settled};

use super::{
    after_publish_error_report, after_publish_failure, after_publish_report, parse_after_publish_args, read_named_zones,
    refuse_published_squashes, split_paused_zones, with_zone_settled, write_zone_pauses,
};
use crate::args::{usage_report, UsageError};
use crate::config::{with_receipts, Config};
use crate::guard::guard_refs_for;
use crate::lock::{locked_act, locked_zone};
use crate::opkey::op_key;
use crate::report::{failure_report, Report};
use crate::shell::ShellContext;
use crate::with_op_log;
use crate::zone_folder_move::{bring_or_leave, FollowedFolder, ZoneFolderOutcome};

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
    let key = op_key(args.key.as_deref(), VERB, &common, &[]);
    let zones: Vec<String> = words.published.iter().chain(&words.moves).cloned().collect();
    let join = ::join::Join::new(&git, &System);
    with_op_log(&git, &common, |log| {
        locked_act(&git, &common, &LockName::Land, &key, &KillPidProbe, VERB, || {
            if zones.len() > 1 {
                let free: Vec<_> = zones
                    .iter()
                    .filter(|zone| {
                        oplog::lock_path(&common, &LockName::Join((*zone).clone())).is_ok_and(|path| !path.exists())
                    })
                    .cloned()
                    .collect();
                split_paused_zones(&git, read_named_zones(&git, &free)?)?;
            }
            let refs = guard_refs_for(config);
            if words.published.is_none() {
                refuse_published_squashes(&git, &refs, &words.moves, &config.integration_branch)?;
            }
            let mut held = Vec::new();
            let mut outcomes = Vec::new();
            let mut pauses = Vec::new();
            let mut settled = Vec::new();
            for zone in &zones {
                let holder = locked_zone(&git, &common, zone, &key, config.join_wait(), || {
                    let named = read_named_zones(&git, std::slice::from_ref(zone))?;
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
                    .map_err(|error| after_publish_error_report(&error, &config.integration_branch))?;
                    let records = read_op_log(&common)
                        .map_err(|_| {
                            after_publish_failure(vec![format!(
                                "the op log could not be read after processing zone {zone}"
                            )])
                        })?
                        .records;
                    for Settled { answer, settled: paths } in moved {
                        let folder = zone_folder(&git, config, &records, zone, named.folder.as_ref());
                        outcomes.push((answer, folder));
                        settled.push((zone.clone(), paths));
                    }
                    pauses.extend(write_zone_pauses(&git, &outcomes, replays));
                    Ok(())
                })?;
                if let Some(holder) = holder {
                    held.push((zone.clone(), holder));
                }
            }
            held.sort_by(|a, b| a.0.cmp(&b.0));
            Ok(with_zone_settled(after_publish_report(&words, &outcomes, &held, &pauses), &settled))
        })
    })
    .unwrap_or_else(|report| report)
}

/// A zone's folder after land's answer: none is Brought(NoFolder); any other is bring_or_leave's answer with
/// `config`, so a refused or failed folder still lets the other zones go on.
fn zone_folder(
    git: &Git,
    config: &Config,
    records: &[OpRecord],
    zone: &str,
    folder: Option<&PathBuf>,
) -> FollowedFolder {
    match folder {
        None => FollowedFolder::Brought(ZoneFolderOutcome::NoFolder),
        Some(folder) => bring_or_leave(git, config, || Some(records), zone, folder),
    }
}
