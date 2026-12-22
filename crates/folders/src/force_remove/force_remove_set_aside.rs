use std::path::Path;
use std::time::Duration;

use gitio::Git;
use oplog::{new_op_id, unix_now, ApplyOutcome, PidProbe};

use super::{force_kept, force_op};
use crate::drop_request::{apply_drop, gone_snapshot_differs, locate_folder, tear_down_dropped, DropRefs, Dropped};
use crate::make::{not_a_folder, read_folder_record, FolderError};
use crate::plan::{attempt_branch, request_branch, snap_ref, zone_branch, PlanError, TRYSNAP_REF_PREFIX};
use crate::record::{FolderKind, FolderRecord};
use crate::remove::{branch_moved, refs_left};
use crate::teardown::{FolderLocks, apply_teardown_with, name_set_aside, SetAside, Teardown};

pub fn force_remove_set_aside(
    git: &Git,
    folder: &Path,
    saved: bool,
    actor: &str,
    pids: &dyn PidProbe,
    folders_wait: Duration,
) -> Result<(Dropped, Vec<SetAside>), FolderError> {
    let (worktree, gone) = locate_folder(git, folder)?;
    let admin_dir = worktree.admin_dir.ok_or_else(|| {
        not_a_folder(folder, "git keeps no admin folder for it, so it is not a Wuji folder")
    })?;
    let record = read_folder_record(&admin_dir)?.ok_or_else(|| not_a_folder(folder, "a worktree with no Wuji folder record"))?;
    let (short, snap_name) = ref_names(&record).map_err(FolderError::Plan)?;
    let branch = format!("refs/heads/{short}");
    let tip = git.read_ref(&branch).map_err(FolderError::Git)?;
    let snapshot = match snap_name.as_deref() {
        Some(name) => git.read_ref(name).map_err(FolderError::Git)?,
        None => None,
    };
    let differs = match &tip {
        Some(oid) => gone_snapshot_differs(git, gone.is_some(), snapshot.as_ref(), oid)?,
        None => false,
    };
    let op_id = new_op_id();
    let kept = force_kept(
        &record.zone, record.request.as_deref(), &op_id, gone.is_none(), saved, differs,
        (tip.as_ref(), snapshot.as_ref()),
    ).map_err(FolderError::Plan)?;
    let folders = name_set_aside(vec![Teardown { path: worktree.path, admin_dir, gone, set_aside: None }]);
    let snap = snap_name.as_deref().zip(snapshot.as_ref());
    let aside = if let Some(oid) = &tip {
        apply_drop(
            git, folder, op_id, DropRefs { branch: &branch, tip: oid, snap, kept: &kept }, actor, &folders,
            FolderLocks { pids, folders_wait },
        )?
    } else {
        let common = git.common_dir().map_err(FolderError::Git)?;
        let op = force_op(op_id, actor, unix_now(), &branch, snap, &kept).map_err(FolderError::Git)?;
        let (valued, aside) = apply_teardown_with(
            git, &common, &op, &[], &folders, &[], &tear_down_dropped, pids, folders_wait,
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
