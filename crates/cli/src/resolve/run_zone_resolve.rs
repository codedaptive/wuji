//! run_zone_resolve: `ccwuji resolve --actor <name>` in a zone folder, which settles the zone replay after-publish
//! paused there and moves the zone onto origin (SPEC-cli 03, "In a zone folder"), under the zone's join lock after
//! recover.
//! No unit test: it runs git, the op log and land, and takes a real lock; zone_resolve_report_tests and
//! zone_resolve_error_report_tests cover its answers. The integration tests
//! crates/cli/tests/across_kits/zone_pause/join_resolve.rs (join_waits_for_zone_resolve_then_goes_on) and
//! after_publish_pause.rs cover, with the ccwuji binary in a throwaway repository: the first run writes the markers,
//! exit 1; the run after the files are fixed moves the zone onto origin, exit 0, next ccwuji status, the pause file
//! gone and the folder at the new tip with a clean status; a join into the zone then goes on.

use std::path::PathBuf;

use folders::{widen_waiting, FolderError};
use gitio::{Git, GitError};
use land::{resolve_zone_replay, ZoneMove, ZoneResolveError, ZoneResolved};
use oplog::KillPidProbe;
use snapshot::{folder_saved_state, SnapshotTarget};

use super::{bring_resolved_folder, zone_resolve_error_report, zone_resolve_report};
use crate::after_publish::read_named_zones;
use crate::args::no_arguments_report;
use crate::config::{snapshot_settings_for, with_receipts, Config};
use crate::context::FolderContext;
use crate::folder::cone_verb_error;
use crate::lock::{lock_name_for, locked_act_waiting};
use crate::opkey::op_key;
use crate::report::{failure_report, snapshot_step_failure, with_settled, Report};
use crate::shell::ShellContext;
use crate::zone_pause::{read_zone_pause, ZONE_PAUSE_FILE};

const VERB: &str = "resolve";

/// Takes no arguments. A missing folder or config, or a verb entry naming no lock, is failure_report. The lock is
/// the verb's for the folder's zone (join-<zone>), the op key the verb and the folder with no moves, unless --key
/// gives one; the actor is context.actor, which actor_for requires as --actor here.
pub fn run_zone_resolve(context: &ShellContext) -> Report {
    let args = &context.args;
    if let Some(usage) = no_arguments_report(VERB, &args.rest, args.json) {
        return usage;
    }
    let (Some(folder), Some(config)) = (&context.folder, &context.config) else {
        let what = format!("{VERB} runs with its folder and the Wuji config, and the shell gave it neither");
        return failure_report(VERB, &what);
    };
    let Some(lock) = lock_name_for(args.verb.lock, &folder.record.zone) else {
        return failure_report(VERB, &format!("{VERB}'s verb entry names no lock"));
    };
    let git = Git::new(&folder.toplevel).with_merge_rules(config.merge_rules());
    let key = op_key(args.key.as_deref(), VERB, &folder.toplevel, &[]);
    match locked_act_waiting(&git, &folder.common, &lock, &key, context.join_wait(), &KillPidProbe, VERB, || {
        act(context, &git, folder, config)
    }) {
        Ok(report) | Err(report) => report,
    }
}

/// Under the lock: the pause in the folder's git dir (read_zone_pause; none is land's NothingToResolve, one the cli
/// cannot read land's NotOurs, each answered without calling land). Before the first run writes the files
/// (files_written false), the conflicted paths HEAD's commit holds are widened into the folder's cone
/// (widen_conflicted); land writes the rest. Then the folder's tree as snapshot builds it (folder_saved_state with the
/// config's excludes and cap, a target of the zone, request "zone-folder" and the actor; no snapshot ref is written),
/// the zone's open requests (read_named_zones) and land's resolve_zone_replay with the config's receipts. Moved brings
/// the folder from folder_tree to the new tip (bring_resolved_folder, with the receipts too): a move git refuses or
/// fails after the index was set to folder_tree leaves the index at the old tip; if that reset fails, the index stays
/// at folder_tree; an earlier failure leaves the index as it was; bring_resolved_folder's Failed says which (IndexAt)
/// and the report names it. The report is given every conflicted path of every round, the pause's files then its
/// resolved, for a failed move's next.
/// Every answer from land lists its settled paths (with_settled, "zone").
fn act(context: &ShellContext, git: &Git, folder: &FolderContext, config: &Config) -> Result<Report, Report> {
    let zone = folder.record.zone.as_str();
    let state = folder.git_dir.join(ZONE_PAUSE_FILE);
    let unread = |error: ZoneResolveError| Err(with_settled(zone_resolve_error_report(error, zone, &[]), &[], "zone"));
    let paused = match read_zone_pause(&folder.git_dir, &folder.toplevel) {
        Ok(Some(paused)) => paused,
        Ok(None) => return unread(ZoneResolveError::NothingToResolve { state }),
        Err(reason) => return unread(ZoneResolveError::NotOurs { path: state, reason }),
    };
    let refusal =
        |error: ZoneResolveError| with_settled(zone_resolve_error_report(error, zone, &paused.files), &[], "zone");
    if !paused.files_written {
        widen_conflicted(context, git, folder, &paused.files).map_err(|error| match error {
            Widen::Git(error) => refusal(ZoneResolveError::Git(error)),
            Widen::Folder(error) => {
                Report { verb: VERB.to_string(), ..cone_verb_error("widen", &error, &folder.record.kind) }
            }
        })?;
    }
    let settings = snapshot_settings_for(config);
    let target = SnapshotTarget {
        zone: zone.to_string(),
        request: "zone-folder".to_string(),
        attempt: None,
        actor: context.actor.clone(),
    };
    let tree = folder_saved_state(&folder.toplevel, &target, &settings.excludes, settings.cap_bytes)
        .map_err(|error| snapshot_step_failure(VERB, &error, None))?
        .tree;
    let requests = read_named_zones(git, &[zone.to_string()])
        .map_err(|report| Report { verb: VERB.to_string(), ..report })?
        .into_iter()
        .flat_map(|named| named.requests)
        .collect::<Vec<_>>();
    let settled = with_receipts(config, |receipts| {
        resolve_zone_replay(git, &folder.toplevel, &tree, &context.actor, receipts, &requests)
    })
    .map_err(refusal)?;
    let moved = match &settled.answer {
        ZoneResolved::Moved { zone_move: ZoneMove::Moved { old, new, .. }, folder_tree } => {
            Some(with_receipts(config, |receipts| {
                bring_resolved_folder(git, &folder.toplevel, folder_tree, old, new, receipts.0)
            }))
        }
        _ => None,
    };
    let conflicted = [paused.files.as_slice(), paused.resolved.as_slice()].concat();
    let report = zone_resolve_report(&paused, zone, &settled.answer, moved.as_ref(), &conflicted);
    Ok(with_settled(report, &settled.settled, "zone"))
}

/// Why widen_conflicted stopped: git failing as it read HEAD's commit, or widen_waiting's refusal.
enum Widen {
    Git(GitError),
    Folder(FolderError),
}

/// Widens the folder's cone by the conflicted `files` HEAD's commit holds (folders' widen_waiting, as `ccwuji folder
/// widen` widens; a path already in the cone adds nothing). A path HEAD's commit lacks (the zone side deleted it in a
/// delete/modify conflict) is not widened, since widen_waiting refuses a path its commit lacks: land's
/// resolve_zone_replay writes it (join's write_conflicted_files). With no such path, or an unborn HEAD, nothing runs.
fn widen_conflicted(context: &ShellContext, git: &Git, folder: &FolderContext, files: &[PathBuf]) -> Result<(), Widen> {
    let Some(head) = git.head(&folder.toplevel).map_err(Widen::Git)?.1 else {
        return Ok(());
    };
    let mut paths = Vec::new();
    for file in files {
        if git.path_kind(&head, file).map_err(Widen::Git)?.is_some() {
            paths.push(file.display().to_string());
        }
    }
    if paths.is_empty() {
        return Ok(());
    }
    widen_waiting(git, &folder.toplevel, &paths, &KillPidProbe, context.folders_wait).map_err(Widen::Folder)?;
    Ok(())
}
