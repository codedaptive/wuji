use std::path::Path;

use wuji_api::{FileSystem, GitFolder, GitHistory, GitObjects, GitRefs, GitRepo, LogOps};
use wuji_types::{
    ApplyOutcome, Dropped, FolderError, FolderKind, FolderRecord, ListedRecord, LockWait, PlanError, SetAside,
    TRYSNAP_REF_PREFIX, attempt_branch, request_branch, snap_ref, zone_branch,
};

use super::{force_kept, force_op};
use crate::drop_request::{apply_drop, locate_folder, tear_down_dropped, DropRefs};
use crate::make::{not_a_folder, read_listed_record};
use crate::plan::KeptOwner;
use crate::remove::{branch_moved, refs_left};
use crate::teardown::{checkout_snap_name, FolderLocks, apply_teardown_with, name_set_aside, Teardown};

#[allow(clippy::too_many_arguments)]
pub fn force_remove_set_aside<G: GitRepo + GitRefs + GitHistory + GitFolder + GitObjects + ?Sized, L: LogOps>(
    git: &G,
    log: &L,
    fs: &dyn FileSystem,
    folder: &Path,
    actor: &str,
    wait: LockWait<'_>,
) -> Result<(Dropped, Vec<SetAside>), FolderError> {
    let (worktree, gone) = locate_folder(git, fs, folder)?;
    let admin_dir = worktree.admin_dir.ok_or_else(|| {
        not_a_folder(folder, "git keeps no admin folder for it, so it is not a Wuji folder")
    })?;
    let (record, _) = read_listed_record(fs, &admin_dir)?
        .ok_or_else(|| not_a_folder(folder, "a worktree with no Wuji folder record"))?;
    let (branch, snap_name) = match &record {
        ListedRecord::Checkout(record) => (record.branch.clone(), Some(checkout_snap_name(record)?)),
        ListedRecord::Folder(record) => {
            let (short, snap_name) = ref_names(record).map_err(FolderError::Plan)?;
            (format!("refs/heads/{short}"), snap_name)
        }
    };
    let tip = git.read_ref(&branch).map_err(FolderError::Git)?;
    let snapshot = match snap_name.as_deref() {
        Some(name) => git.read_ref(name).map_err(FolderError::Git)?,
        None => None,
    };
    let op_id = log.new_op_id();
    let kept = force_kept(&kept_owner(&record), &op_id, (tip.as_ref(), snapshot.as_ref())).map_err(FolderError::Plan)?;
    let folders = name_set_aside(log, vec![Teardown { path: worktree.path, admin_dir, gone, set_aside: None }]);
    let snap = snap_name.as_deref().zip(snapshot.as_ref());
    let aside = if let Some(oid) = &tip {
        apply_drop(
            git, log, fs, folder, op_id, DropRefs { branch: &branch, tip: oid, snap, kept: &kept }, actor, &folders,
            FolderLocks { wait },
        )?
    } else {
        let common = git.common_dir().map_err(FolderError::Git)?;
        let op = force_op(op_id, actor, log.unix_now(), &branch, snap, &kept).map_err(FolderError::Git)?;
        let (valued, aside) = apply_teardown_with(
            git, log, fs, &common, &op, &[], &folders, &[], &tear_down_dropped, wait,
        )?;
        match valued.outcome {
            ApplyOutcome::Done(_) => aside,
            ApplyOutcome::Failed(record) => return Err(refs_left(git, folder, &branch, &record)?),
            ApplyOutcome::Repeated(_) => {
                return Err(branch_moved(&branch, git.read_ref(&branch).map_err(FolderError::Git)?));
            }
        }
    };
    let mut names = kept.into_iter().map(|(name, _)| name);
    let dropped = match (tip, names.next()) {
        (_, None) => Dropped::Nothing,
        (Some(_), branch) => Dropped::Kept { branch, snapshot: names.next() },
        (None, snapshot) => Dropped::Kept { branch: None, snapshot },
    };
    Ok((dropped, aside))
}

fn kept_owner(record: &ListedRecord) -> KeptOwner {
    match record {
        ListedRecord::Checkout(record) => KeptOwner::Checkout { branch: record.branch.clone() },
        ListedRecord::Folder(record) => match &record.request {
            None => KeptOwner::Zone { zone: record.zone.clone() },
            Some(request) => KeptOwner::Request { zone: record.zone.clone(), request: request.clone() },
        },
    }
}

fn ref_names(record: &FolderRecord) -> Result<(String, Option<String>), PlanError> {
    let zone = &record.zone;
    let request = record.request.as_deref().unwrap_or_default();
    match record.kind {
        FolderKind::Zone => Ok((zone_branch(zone)?, None)),
        FolderKind::Request => Ok((request_branch(zone, request)?, Some(snap_ref(zone, request)?))),
        FolderKind::Attempt(k) => Ok((
            attempt_branch(zone, request, k)?,
            Some(format!("{TRYSNAP_REF_PREFIX}{zone}/{request}/{k}")),
        )),
    }
}
