//! run_after_publish: `ccwuji after-publish [<zone>] [--move <zone>]...`. Under `land` and the join lock of each
//! named zone (locked_zones_act), every named zone whose join lock is free is moved onto the origin a publish left by
//! land's after_publish_settling (with the published zone held or none named, after a hotfix, by land's
//! after_hotfix_settling), each replay settling the conflicted paths the config's `receipts` list matches, then
//! each such zone's folder brought to its zone branch's tip, except a folder on a partner merge, which is left where
//! it is. A zone whose join lock is held is left out, its branch and folder untouched. --key names the lock holder
//! only, never passed to the op log.
//! After land's Ok answer (Moved, Current or Conflicted), each moved zone's folder is brought to its tip from gitio and
//! the op log only (bring_or_leave, then bring_zone_folder): no branch op, no saved check, nothing before land's call
//! but reading the free zones' folders and open requests. A refused or failed folder never stops the other zones; a
//! folder that is gone is skipped; a repeat answers Current for each zone that Moved and brings the folders left
//! behind.
//! No sibling test: it takes real locks and runs git, the op log and land; parse_after_publish_args_tests,
//! zone_folder_move's find_zone_old_tests, zone_values_tests and zone_folder_lines_tests, zone_move_lines_tests,
//! zone_held_line_tests, after_publish_report_tests, after_publish_error_report_tests, with_receipts_tests and
//! with_zone_settled_tests cover its decisions.
//! The integration tests crates/cli/tests/across_kits/after_publish/{moves,refusals,requests,guards}.rs cover, with
//! the ccwuji binary: folders several joins behind, Current and Conflicted zones' folders, and a folder left on a
//! pre-replay tip by a refused repeat, each brought to the tip; no folder; already at the tip; a gone zone or request
//! folder skipped and still registered; an unstaged edit in the way, an unmerged index and a staged edit each refuse
//! that folder, the others still moved, exit 3, and clearing it then repeating finishes; open requests listed to
//! rebase; SquashOfNotInZone refused; no branch op for a folder move; the land lock held by a live pid, exit 4; a held
//! join lock leaving that zone out while the other moves, exit 3; without a config, exit 2.
//! The --moves-alone form after a hotfix and a folder on a partner merge have no integration test here;
//! after_publish_report_tests covers the on-merge line and field.

use std::path::{Path, PathBuf};

use gitio::Git;
use join::Settled;
use land::{ZoneMove, ZoneRequests};
use oplog::{read_op_log, KillPidProbe, OpRecord};

use super::{
    after_publish_error_report, after_publish_failure, after_publish_report, parse_after_publish_args, read_named_zones,
    with_zone_settled,
};
use crate::args::{usage_report, UsageError};
use crate::config::with_receipts;
use crate::guard::guard_refs_for;
use crate::lock::locked_zones_act;
use crate::opkey::op_key;
use crate::report::{failure_report, Report};
use crate::shell::ShellContext;
use crate::zone_folder_move::{bring_or_leave, FollowedFolder, ZoneFolderOutcome};

const VERB: &str = "after-publish";

/// The config, then the words read by parse_after_publish_args (an Err is after-publish's usage report, exit 2,
/// before the verb runs git). Then, under `land` and the named zones' join locks after recover (locked_zones_act),
/// keyed by --key or op_key("after-publish", the common dir), over the free zones (those whose join lock was taken)
/// in line order: their folders and open requests (read_named_zones); land's after_publish_settling as the context's
/// actor with the config's receipts (with_receipts) when the published zone is free, the published zone first, else
/// land's after_hotfix_settling over them, and no land call with none free (a refusal is
/// after_publish_error_report); the op log read once; then for each ZoneMove in order, the folder of the zone it
/// names (zone_folder); reported by after_publish_report with the held zones, then each moved zone's settled paths
/// (with_zone_settled; an empty object with no land call). An op log that cannot be read is a failure saying the
/// zones moved and their folders did not.
pub fn run_after_publish(context: &ShellContext, cwd: &Path) -> Report {
    let args = &context.args;
    let Some(config) = &context.config else {
        return failure_report(VERB, "no config for a verb that needs it; the shell loads it before after-publish runs");
    };
    let words = match parse_after_publish_args(&args.rest, args.dash_dash, config) {
        Ok(words) => words,
        Err(reason) => {
            return usage_report(&UsageError { verb: Some(VERB.to_string()), reason, json: args.json });
        }
    };
    let git = Git::new(cwd);
    let common = match git.common_dir() {
        Ok(common) => common,
        Err(_) => return failure_report(VERB, "git could not name the repository's common dir"),
    };
    let key = op_key(args.key.as_deref(), VERB, &common, &[]);
    let zones: Vec<String> = words.published.iter().chain(&words.moves).cloned().collect();
    locked_zones_act(&git, &common, &zones, &key, &KillPidProbe, VERB, |held| {
        let is_free = |zone: &String| !held.iter().any(|(held, _)| held == zone);
        let free: Vec<String> = zones.iter().filter(|zone| is_free(zone)).cloned().collect();
        let named = read_named_zones(&git, &free)?;
        let requests: Vec<ZoneRequests> = named
            .iter()
            .map(|zone| ZoneRequests { zone: zone.zone.clone(), requests: zone.requests.clone() })
            .collect();
        let refs = guard_refs_for(config);
        let moved = with_receipts(config, |receipts| match requests.split_first() {
            None => Ok(Vec::new()),
            Some((published, others)) if words.published.as_ref().is_some_and(is_free) => {
                land::after_publish_settling(&git, &refs, published, others, &context.actor, receipts)
            }
            Some(_) => land::after_hotfix_settling(&git, &refs, &requests, &context.actor, receipts),
        })
        .map_err(|error| after_publish_error_report(&error, &config.integration_branch))?;
        let settled: Vec<(String, Vec<PathBuf>)> =
            moved.iter().map(|Settled { answer, settled }| (zone_of(answer).to_string(), settled.clone())).collect();
        let records = read_op_log(&common)
            .map_err(|_| {
                after_publish_failure(vec![
                    "the op log could not be read; the zones are moved and their folders are not".to_string()
                ])
            })?
            .records;
        let zones: Vec<_> = moved
            .into_iter()
            .map(|Settled { answer: zone_move, .. }| {
                let name = zone_of(&zone_move);
                let folder = named.iter().find(|zone| zone.zone == name).and_then(|zone| zone.folder.as_ref());
                let outcome = zone_folder(&git, &records, name, folder);
                (zone_move, outcome)
            })
            .collect();
        Ok(with_zone_settled(after_publish_report(&words, &zones, held), &settled))
    })
    .unwrap_or_else(|report| report)
}

/// The zone a ZoneMove names, arm by arm: its folder is looked up by this name, never by order.
fn zone_of(zone_move: &ZoneMove) -> &str {
    match zone_move {
        ZoneMove::Moved { zone, .. } => zone,
        ZoneMove::Current { zone, .. } => zone,
        ZoneMove::Conflicted { zone, .. } => zone,
    }
}

/// A zone's folder after land's answer: none is Brought(NoFolder); any other is bring_or_leave's answer, so a
/// refused or failed folder still lets the other zones go on.
fn zone_folder(git: &Git, records: &[OpRecord], zone: &str, folder: Option<&PathBuf>) -> FollowedFolder {
    match folder {
        None => FollowedFolder::Brought(ZoneFolderOutcome::NoFolder),
        Some(folder) => bring_or_leave(git, || Some(records), zone, folder),
    }
}
