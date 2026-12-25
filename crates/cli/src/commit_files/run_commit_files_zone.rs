use wuji_system::System;
use std::fs;
use std::path::PathBuf;

use folders::read_zone_merge;
use gitio::Git;
use verbs::context::FolderContext;
use verbs::lock::locked_act_waiting;
use verbs::opkey::op_key;
use verbs::report::{failure_report, Report};
use verbs::zone_pause::refuse_if_paused;
use wuji_api::LogOps;
use wuji_types::{LockName, Oid, RefMove};

use super::apply_zone_commit::apply_zone_commit;
use super::commit_paths_step::commit_paths_step;
use super::tip_for_commit::tip_for_commit;
use super::write_pending_commit::write_pending_commit;
use super::{on_merge_refusal, zone_commit_op, PendingCommit};
use crate::lock::wait_notice;
use crate::moot::note_recovered;
use crate::shell::ShellContext;
use crate::{record_for_verb, with_op_log};

const VERB: &str = "commit-files";
/// The pending marker's file name in the zone folder's own git dir.
const MARKER: &str = "wuji-commit-files-pending";

pub(super) fn run_commit_files_zone(
    context: &ShellContext,
    folder: &FolderContext,
    paths: &[PathBuf],
    message: &str,
) -> Report {
    let zone = match record_for_verb(VERB, folder) {
        Ok(record) => record.zone.as_str(),
        Err(refusal) => return refusal,
    };
    let merge = match read_zone_merge(&System, &folder.git_dir) {
        Ok(merge) => merge,
        Err(error) => return failure_report(VERB, &format!("the record of {}: {error}", folder.toplevel.display())),
    };
    if let Some(report) = on_merge_refusal(zone, &folder.toplevel, merge.as_ref()) {
        return report;
    }
    let git = Git::new(&folder.toplevel);
    let key = op_key(context.args.key.as_deref(), VERB, &folder.toplevel, &[]);
    let join_lock = LockName::Join(zone.to_string());
    with_op_log(&git, &folder.common, |log| {
        note_recovered(locked_act_waiting(log, &join_lock, &key, context.join_wait(), &wait_notice, VERB, None, || {
            let folders = ::folders::Folders::new(&git, log, &System);
            let nothing = format!("nothing was committed and zone/{zone} did not move");
            refuse_if_paused(&git, &folders, &System, VERB, zone, &nothing)?;
            let read = tip_for_commit(&git, folder, &folder.git_dir.join(MARKER), paths)?;
            commit_and_move(context, log, folder, read, paths, message)
        }))
    })
    .unwrap_or_else(|report| report)
}

fn commit_and_move<L: LogOps>(
    context: &ShellContext,
    log: &L,
    folder: &FolderContext,
    read: (Oid, bool),
    paths: &[PathBuf],
    message: &str,
) -> Result<Report, Report> {
    let (tip, index_at_tip) = read;
    let zone = record_for_verb(VERB, folder)?.zone.as_str();
    let (top, marker) = (folder.toplevel.as_path(), &folder.git_dir.join(MARKER));
    write_pending_commit(marker, &PendingCommit { tip: tip.clone(), paths: paths.to_vec() })?;
    let written = snapshot::commit_paths(&Git::new(top), &System, &tip, paths, message);
    let (answer, remove_marker) = match commit_paths_step(written, zone, &tip, index_at_tip, paths) {
        Err(stop) => stop,
        Ok(commit) => {
            let one =
                RefMove { refname: format!("refs/heads/zone/{zone}"), old: Some(tip.clone()), new: commit.clone() };
            let key = op_key(context.args.key.as_deref(), VERB, top, &[one]);
            let op = zone_commit_op(zone, &tip, &commit, &key, &context.actor, log.new_op_id(), log.unix_now());
            apply_zone_commit(log.apply_protected(&op, &context.protected), zone, top, &tip, &commit, paths)
        }
    };
    if remove_marker {
        let _ = fs::remove_file(marker);
    }
    answer
}
