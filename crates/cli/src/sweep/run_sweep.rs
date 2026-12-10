//! run_sweep: `ccwuji sweep [--idle-days <n>] [--ref <full ref name>]...`, the refs folders' sweep picks (closed
//! requests' snapshot refs, joined leftover branches, replay records of zones the config no longer lists, the
//! caller's extra refs) deleted in one op, then, only with --idle-days, the build dirs of
//! folders idle that long cleared. Under the folders lock after recover, waiting up to the binary's bound
//! (ShellContext's folders_wait) for a holder: sweep_refs deletes refs of every zone, so no one join lock covers
//! it. --key names the lock holder only, never passed to the op log: sweep_refs draws its own op id, and a repeat
//! finds nothing left to sweep. Last, once the verb holds no lock, the folders teardowns set aside and did not
//! finish deleting are deleted (sweep_set_aside, which takes no lock). When the locked part finished but the lock's
//! release failed, sweep_set_aside does not run (the verb may still hold the lock): sweep_unreleased_report names
//! what was swept with the release failure's exit and next.
//! No sibling test: it takes a real lock and runs git, the op log and folders; parse_sweep_args_tests,
//! config_zones_tests, no_zones_report_tests, folders_error_report_tests, sweep_report_tests,
//! sweep_report_held_tests, sweep_build_failure_report_tests and sweep_unreleased_report_tests cover its decisions.
//! The integration tests crates/cli/tests/across_kits/snapshot_overlap_disk_sweep/{sweep,guards}.rs cover: sweep with
//! an extra ref deletes it in one folder-sweep-refs op with the actor; sweep keeps a configured zone's
//! refs/wuji/replayed/ record and deletes a removed zone's; sweep --idle-days 0 clears build dirs, without it none; a
//! refused extra ref (refs/heads/...) deletes nothing, exit 3; sweep with a config of no zones refused, exit 3, nothing
//! deleted; the folders lock held by a live pid, exit 4; without a config, exit 2; a joined request folder deleted by
//! hand is torn down, named on a "tore down gone folder" line and in JSON gone; a folder under a parent that refuses
//! reading is left, named with its why on a "left unreachable folder" line and in JSON unreachable, with the next to
//! reach its volume. crates/cli/tests/folder_runs/set_aside_remove_tests.rs
//! (set_aside_remove_failed_deletion_and_sweep) covers the set-aside lines: a set-aside folder sweep cannot delete is
//! named with its why on a "left files set aside at" line and in JSON set_aside_left; once it can, it is deleted, named
//! on a "deleted files set aside at" line and in JSON set_aside.
//! crates/cli/tests/across_kits/snapshot_overlap_disk_sweep/sweep_held.rs covers a gone, joined folder whose last
//! snapshot holds work its branch lacks: it is held, named with its why on a "left gone folder" line and in JSON
//! held, with the next to remove it with --drop.

use std::path::Path;

use gitio::Git;
use oplog::{KillPidProbe, LockName};

use super::{parse_sweep_args, sweep_build_failure_report, sweep_report, sweep_unreleased_report};
use crate::args::{usage_report, UsageError};
use crate::lock::locked_act_waiting;
use crate::opkey::op_key;
use crate::report::{failure_report, Report};
use crate::shell::ShellContext;
use crate::upkeep::{config_zones, folders_error_report, no_zones_report};

const VERB: &str = "sweep";

/// The words read by parse_sweep_args (an Err is sweep's usage report, exit 2, before the verb runs git); the config's
/// zones (config_zones; none is no_zones_report, exit 3). Then, under the folders lock after recover
/// (locked_act_waiting, waiting up to `context.folders_wait` for a holder, then busy, exit 4), keyed by --key or
/// op_key("sweep", the common dir): folders' sweep_refs as the context's actor over every zone, the extra refs and the
/// protected refs (a refusal or failure is folders_error_report, nothing deleted), which also tears down each gone,
/// joined folder and names each unreachable one; then, only with --idle-days, sweep_build (a failure is
/// sweep_build_failure_report naming the refs already deleted). A lock refusal, recover failure or failure of the
/// locked part is its report, and nothing more runs. When the locked part finished but the lock's release failed, the
/// report is sweep_unreleased_report of the refs and build-dir results with the release's report, and sweep_set_aside
/// does not run. Otherwise, with the lock released, sweep_set_aside over the common dir; the refs, build-dir and
/// set-aside results are all reported by sweep_report.
pub fn run_sweep(context: &ShellContext, cwd: &Path) -> Report {
    let args = &context.args;
    let words = match parse_sweep_args(&args.rest, args.dash_dash) {
        Ok(words) => words,
        Err(reason) => {
            return usage_report(&UsageError { verb: Some(VERB.to_string()), reason, json: args.json });
        }
    };
    let Some(config) = &context.config else {
        return failure_report(VERB, "no config for a verb that needs it; the shell loads it before sweep runs");
    };
    let Some(zones) = config_zones(config) else {
        return no_zones_report(VERB);
    };
    let git = Git::new(cwd);
    let common = match git.common_dir() {
        Ok(common) => common,
        Err(_) => return failure_report(VERB, "git could not name the repository's common dir"),
    };
    let key = op_key(args.key.as_deref(), VERB, &common, &[]);
    // The act's results, set only when the act returns Ok: an Err with them set is the lock's release failing, for
    // which locked_act_waiting returns the release's report alone.
    let mut done = None;
    let locked = locked_act_waiting(
        &git,
        &common,
        &LockName::Folders,
        &key,
        context.folders_wait,
        &KillPidProbe,
        VERB,
        || {
            let swept = folders::sweep_refs(&git, &context.actor, &zones, &words.refs, &context.protected)
                .map_err(|error| folders_error_report(VERB, &error))?;
            let build = match words.idle_days {
                Some(days) => Some(
                    folders::sweep_build(&git, days)
                        .map_err(|error| sweep_build_failure_report(&swept.deleted, &error))?,
                ),
                None => None,
            };
            done = Some((swept.clone(), build.clone()));
            Ok((swept, build))
        },
    );
    match (locked, done) {
        (Ok((swept, build)), _) => sweep_report(&swept, build.as_ref(), &folders::sweep_set_aside(&common)),
        (Err(release), Some((swept, build))) => sweep_unreleased_report(&swept, build.as_ref(), release),
        (Err(report), None) => report,
    }
}
