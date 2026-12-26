use wuji_system::System;
use std::path::PathBuf;

use folders::widen_waiting;
use gitio::Git;
use land::resolve_zone_replay;
use snapshot::folder_saved_state;
use verbs::config::{snapshot_settings_for, with_receipts, Config};
use verbs::context::FolderContext;
use verbs::lock::{lock_name_for, locked_act_waiting};
use verbs::opkey::op_key;
use verbs::report::{failure_report, git_folder_gone, snapshot_step_failure, with_settled, Holder, Report};
use verbs::zone_pause::{read_zone_pause, ZONE_PAUSE_FILE};
use wuji_api::GitFolder;
use wuji_types::{FolderError, GitError, SnapshotTarget, ZoneMove, ZoneResolveError, ZoneResolved};

use super::{bring_resolved_folder, zone_resolve_error_report, zone_resolve_report};
use crate::after_publish::{read_named_zones, zone_move_lines};
use crate::args::no_arguments_report;
use crate::folder::cone_verb_error;
use crate::join::not_replayed_part;
use crate::lock::{folder_wait, wait_notice};
use crate::moot::note_recovered;
use crate::shell::ShellContext;
use crate::{record_for_verb, with_op_log};

const VERB: &str = "resolve";

pub fn run_zone_resolve(context: &ShellContext) -> Report {
    let args = &context.args;
    if let Some(usage) = no_arguments_report(VERB, &args.rest, args.json) {
        return usage;
    }
    let (Some(folder), Some(config)) = (&context.folder, &context.config) else {
        let what = format!("{VERB} runs with its folder and the Wuji config, and the shell gave it neither");
        return failure_report(VERB, &what);
    };
    let record = match record_for_verb(VERB, folder) {
        Ok(record) => record,
        Err(refusal) => return refusal,
    };
    let Some(lock) = lock_name_for(args.verb.lock, &record.zone) else {
        return failure_report(VERB, &format!("{VERB}'s verb entry names no lock"));
    };
    let git = Git::new(&folder.toplevel).with_merge_rules(config.merge_rules());
    let key = op_key(args.key.as_deref(), VERB, &folder.toplevel, &[]);
    with_op_log(&git, &folder.common, |log| {
        let resolved = || act(context, &git, log, folder, config);
        let wait = context.join_wait();
        match note_recovered(locked_act_waiting(log, &lock, &key, wait, &wait_notice, VERB, None, resolved)) {
            Ok(report) | Err(report) => report,
        }
    })
}

fn act<L: wuji_api::LogOps>(context: &ShellContext, git: &Git, log: &L, folder: &FolderContext, config: &Config) -> Result<Report, Report> {
    let record = record_for_verb(VERB, folder)?;
    let zone = record.zone.as_str();
    let state = folder.git_dir.join(ZONE_PAUSE_FILE);
    let own = Some(folder.toplevel.as_path());
    let unread = |error: ZoneResolveError| {
        Err(with_settled(zone_resolve_error_report(error, zone, &[], &[], &state, own), &[], "zone"))
    };
    let paused = match read_zone_pause(&System, &folder.git_dir, &folder.toplevel) {
        Ok(Some(paused)) => paused,
        Ok(None) => return unread(ZoneResolveError::NothingToResolve { state: state.clone() }),
        Err(reason) => return unread(ZoneResolveError::NotOurs { path: state.clone(), reason }),
    };
    let refusal = |error: ZoneResolveError| {
        let report = zone_resolve_error_report(error, zone, &paused.files, &paused.resolved, &state, own);
        with_settled(report, &[], "zone")
    };
    if !paused.files_written {
        widen_conflicted(context, git, log, folder, &paused.files).map_err(|error| match error {
            Widen::Git(error) => git_folder_gone(VERB, &error, &folder.toplevel, Vec::new())
                .unwrap_or_else(|| refusal(ZoneResolveError::Git(error))),
            Widen::Folder(error) => {
                Report { verb: VERB.to_string(), ..cone_verb_error("widen", &error, &folder.toplevel, &record.kind) }
            }
        })?;
    }
    let settings = snapshot_settings_for(config);
    let target = SnapshotTarget::Request {
        zone: zone.to_string(),
        request: "zone-folder".to_string(),
        attempt: None,
        actor: context.actor.clone(),
    };
    let tree = folder_saved_state(git, &System, &target, &settings.excludes, settings.cap_bytes)
        .map_err(|error| snapshot_step_failure(VERB, &error, None, Holder::Request, Some(&folder.toplevel)))?
        .tree;
    let requests = read_named_zones(git, &[zone.to_string()], Some(&folder.toplevel))
        .map_err(|report| Report { verb: VERB.to_string(), ..report })?
        .into_iter()
        .flat_map(|named| named.requests)
        .collect::<Vec<_>>();
    let conflicted = [paused.files.as_slice(), paused.resolved.as_slice()].concat();
    let join = ::join::Join::new(git, log, &System);
    let settled = with_receipts(config, |receipts| {
        resolve_zone_replay(git, log, &join, &System, &folder.toplevel, &tree, &context.actor, receipts, &requests)
    })
    .map_err(refusal)?;
    let moved = match &settled.answer {
        ZoneResolved::Moved { zone_move: zone_move @ ZoneMove::Moved { old, new, .. }, folder_tree, not_replayed } => {
            let brought = with_receipts(config, |receipts| {
                bring_resolved_folder(git, &folder.toplevel, folder_tree, old, new, receipts.0)
            });
            Some(brought.map_err(|error| {
                let earlier = not_replayed_part(not_replayed).0.into_iter().chain(zone_move_lines(zone_move)).collect();
                let report = git_folder_gone(VERB, &error, &folder.toplevel, earlier)
                    .unwrap_or_else(|| failure_report(VERB, &error.to_string()));
                with_settled(report, &settled.settled, "zone")
            })?)
        }
        _ => None,
    };
    let report = zone_resolve_report(&paused, zone, &settled.answer, moved.as_ref(), &conflicted);
    Ok(with_settled(report, &settled.settled, "zone"))
}

enum Widen {
    Git(GitError),
    Folder(FolderError),
}

fn widen_conflicted<L: wuji_api::LogOps>(context: &ShellContext, git: &Git, log: &L, folder: &FolderContext, files: &[PathBuf]) -> Result<(), Widen> {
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
    widen_waiting(git, log, &System, &folder.toplevel, &paths, folder_wait(context.folders_wait))
        .map_err(Widen::Folder)?;
    Ok(())
}
