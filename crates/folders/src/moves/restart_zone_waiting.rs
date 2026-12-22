use std::time::Duration;

use gitio::{Git, Worktree};
use oplog::{new_op_id, read_op_log, unix_now, ApplyOutcome, Op, PidProbe, RefMove};

use super::apply_with_files::apply_with_files;
use super::move_files::move_files;
use super::refused::refused;
use super::restart_done_check::restart_done_check;
use super::restart_head_moved::restart_head_moved;
use super::restart_repeat_guard::restart_repeat_guard;
use super::{move_op, RestartZone, Restarted};
use crate::make::{
    failed_op_refusal, folder_id, read_record_and_partners, set_zone_cone, with_folder_lock, with_folders_lock,
    write_folder_record, zone_paths_record, FolderError,
};
use crate::plan::{zone_branch, zone_sparse_paths, DROPPED_REF_PREFIX};
use crate::remove::listed_wuji_folders;
use crate::{folder_unsaved, FolderKind, FolderRecord, UnsavedCounts};

pub fn restart_zone_waiting(
    git: &Git, request: &RestartZone<'_>, pids: &dyn PidProbe, wait: Duration,
) -> Result<Restarted, FolderError> {
    let common = git.common_dir().map_err(FolderError::Git)?;
    let short = zone_branch(request.zone).map_err(FolderError::Plan)?;
    let key = format!("folders:restart:{short}");
    with_folders_lock(git, &common, request.key.unwrap_or(&key), wait, pids, || {
        let folders = listed_wuji_folders(git)?;
        let (entry, existing) = standing_folder(request.zone, &folders)?;
        let folder = &entry.path;
        let origin = format!("refs/heads/{}", request.origin_branch);
        let on_origin = match git.read_ref(&origin).map_err(FolderError::Git)? {
            Some(tip) => git.is_ancestor(request.start, &tip).map_err(FolderError::Git)?,
            None => false,
        };
        let (mut op, record) = restart_plan(request, entry, existing, folder_unsaved(git, folder)?, on_origin)?;
        let [backup, zone_move] = op.moves.as_slice() else {
            unreachable!("restart_plan creates the backup and moves the zone");
        };
        let git_dir = git.git_dir(folder).map_err(FolderError::Git)?;
        let mut read = read_record_and_partners(&git_dir)?
            .filter(|r| r.record == *existing)
            .ok_or_else(|| refused(format!("the record of {} changed", folder.display())))?;
        if let Some(key) = restart_repeat_guard(
            request, entry.head.as_ref(), &record, existing, read.merge.is_none(), &zone_move.refname,
            || read_op_log(&common).map(|log| log.records),
        ).map_err(FolderError::Oplog)? {
            op.key = key;
        }
        read.record = record;
        read.merge = None;
        let files = || {
            let (branch, tip) = git.head(folder).map_err(FolderError::Git)?;
            if restart_head_moved((&entry.branch, &entry.head), (&branch, &tip)) {
                return Err(refused(format!("HEAD of {} changed before restart", folder.display())));
            }
            move_files(git, folder, &backup.new, request.start, None, request.receipts)?;
            set_zone_cone(git, folder, &read.record, Some(request.start))?;
            write_folder_record(&git_dir, &read)
        };
        let id = folder_id(&git_dir)?;
        let outcome = with_folder_lock(git, &common, &id, &format!("folder:restart:{id}"), wait, pids, || {
            apply_with_files(git, &common, &op, request.protected, &files)
        })?;
        let done = match outcome {
            ApplyOutcome::Done(done) => done,
            ApplyOutcome::Repeated(done) => {
                if entry.head.as_ref() != Some(request.start) || existing.base != *request.start {
                    return Err(refused(format!("operation key {} was used before the zone moved on", done.key)));
                }
                done
            }
            ApplyOutcome::Failed(failed) => {
                return Err(failed_op_refusal(&failed).unwrap_or_else(|| FolderError::StepRefused {
                    why: format!("restart {} did not move the refs", failed.op_id),
                }));
            }
        };
        let kept_ref = kept_name(&short, &done.op_id);
        restart_done_check(done, &op.op_id, kept_ref, &zone_move.refname, request.start, |name| {
            git.read_ref(name).map_err(FolderError::Git)
        })
    })
}

fn kept_name(short: &str, op_id: &str) -> String {
    format!("{DROPPED_REF_PREFIX}{short}/{op_id}")
}

pub(super) fn standing_folder<'a>(
    zone: &str, folders: &'a [(Worktree, FolderRecord)],
) -> Result<&'a (Worktree, FolderRecord), FolderError> {
    let mut standing = None;
    for pair @ (entry, record) in folders.iter().filter(|(_, record)| record.zone == zone) {
        let path = entry.path.display();
        match record.kind {
            FolderKind::Request => return Err(refused(format!("zone {zone} has an open request folder at {path}"))),
            FolderKind::Attempt(_) => return Err(refused(format!("zone {zone} has an attempt folder at {path}"))),
            FolderKind::Zone if standing.is_some() => {
                return Err(refused(format!("zone {zone} has multiple zone folders")))
            }
            FolderKind::Zone => standing = Some(pair),
        }
    }
    standing.ok_or_else(|| refused(format!("zone {zone} has no zone folder")))
}

pub(super) fn restart_plan(
    request: &RestartZone<'_>, entry: &Worktree, existing: &FolderRecord,
    unsaved: UnsavedCounts, on_origin: bool,
) -> Result<(Op, FolderRecord), FolderError> {
    let short = zone_branch(request.zone).map_err(FolderError::Plan)?;
    let branch = format!("refs/heads/{short}");
    if entry.branch.as_ref() != Some(&branch) || entry.prunable {
        return Err(refused(format!("{} must be on {branch}", entry.path.display())));
    }
    let old = entry.head.as_ref().ok_or_else(|| FolderError::ZoneBranchMissing { branch: branch.clone() })?;
    if unsaved != UnsavedCounts::default() {
        return Err(FolderError::NotSaved { path: entry.path.clone() });
    }
    if !on_origin {
        return Err(refused(format!("{} is not contained in refs/heads/{}", request.start, request.origin_branch)));
    }
    let cone = zone_sparse_paths(request.paths, &[]).map_err(FolderError::Plan)?;
    let mut record = zone_paths_record(&entry.path, existing, &cone)?;
    record.base = request.start.clone();
    let mut op = move_op(new_op_id(), request.actor.into(), unix_now(), &branch, old, request.start);
    op.kind = "folder-restart".into();
    op.key = request.key.map(str::to_owned).unwrap_or_else(|| format!("folders:restart:{short}:{}", op.op_id));
    op.reason = format!("restart {short} at {}", request.start);
    op.moves.insert(0, RefMove { refname: kept_name(&short, &op.op_id), old: None, new: old.clone() });
    Ok((op, record))
}
