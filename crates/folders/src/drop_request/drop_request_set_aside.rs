use std::path::{Path, PathBuf};

use gitio::{Git, Oid};
use oplog::new_op_id;

use super::{apply_drop, gone_snapshot_differs, kept_refs, locate_folder, partner_holders, Dropped};
use crate::make::FolderError;
use crate::plan::snap_ref;
use crate::record::{FolderKind, FolderRecord};
use crate::remove::{attempts_refusal, folder_state, step_check, unsaved_refusal, Joined};
use crate::teardown::{name_set_aside, SetAside, Teardown};

pub fn drop_request_set_aside(
    git: &Git,
    folder: &Path,
    saved: bool,
    refused: &[PathBuf],
    cap: Option<u64>,
    receipts: &dyn Fn(&Path) -> bool,
    actor: &str,
) -> Result<(Dropped, Vec<SetAside>), FolderError> {
    let (worktree, gone) = locate_folder(git, folder)?;
    let present = gone.is_none();
    if present {
        if let Some(err) = unsaved_refusal(folder, true, refused, cap) {
            return Err(err);
        }
    }
    let Some(admin_dir) = worktree.admin_dir.clone() else {
        return Err(not_a_folder(folder, "git keeps no admin folder for it, so it is not a Wuji folder"));
    };
    let (head, tip, record) = folder_state(git, folder, &worktree, &admin_dir, !present)?;
    let request = request_of(folder, &record)?;
    let joined = is_joined(git, folder, &record, &request, &head, &tip, receipts)?;
    attempts_refusal(git, folder, &record.zone, &request)?;
    let snap_name = snap_ref(&record.zone, &request).map_err(FolderError::Plan)?;
    let snap_tip = git.read_ref(&snap_name).map_err(FolderError::Git)?;
    if present && !saved && snap_tip.is_none() {
        return Err(FolderError::NotRemovedUnsaved {
            path: folder.to_path_buf(),
            refused: refused.to_vec(),
            cap,
        });
    }
    let holders = partner_holders(git, &record.zone, &request)?;
    if !holders.is_empty() {
        return Ok((Dropped::PartnerOf { folders: holders }, Vec::new()));
    }
    let differs = gone_snapshot_differs(git, !present, snap_tip.as_ref(), &tip)?;
    let op_id = new_op_id();
    let kept = kept_refs(&record.zone, &request, &op_id, joined, present, saved, differs, &tip, snap_tip.as_ref())
        .map_err(FolderError::Plan)?;
    let teardowns = name_set_aside(vec![Teardown {
        path: worktree.path,
        admin_dir,
        gone,
        set_aside: None,
    }]);
    let snap = snap_tip.as_ref().map(|oid| (snap_name.as_str(), oid));
    let aside = apply_drop(git, folder, op_id, &head, &tip, snap, &kept, actor, &teardowns)?;
    if kept.is_empty() {
        return Ok((Dropped::Nothing, aside));
    }
    let named = |leaf: &str| kept.iter().map(|(name, _)| name).find(|name| name.ends_with(leaf)).cloned();
    Ok((Dropped::Kept { branch: named("/branch"), snapshot: named("/snapshot") }, aside))
}

fn not_a_folder(folder: &Path, reason: &str) -> FolderError {
    FolderError::NotAFolder {
        path: folder.to_path_buf(),
        reason: reason.to_string(),
    }
}

/// The request `record` names. An attempt record is AttemptFolder; a request record naming none is NotAFolder; a zone
/// record answers an empty name, which step_check then refuses as ZoneFolder.
fn request_of(folder: &Path, record: &FolderRecord) -> Result<String, FolderError> {
    match (record.kind, &record.request) {
        (FolderKind::Attempt(k), _) => Err(FolderError::AttemptFolder {
            path: folder.to_path_buf(),
            k,
        }),
        (FolderKind::Zone, _) => Ok(String::new()),
        (FolderKind::Request, Some(request)) => Ok(request.clone()),
        (FolderKind::Request, None) => Err(not_a_folder(folder, "its record names no request")),
    }
}

fn is_joined(
    git: &Git,
    folder: &Path,
    record: &FolderRecord,
    request: &str,
    head: &str,
    tip: &Oid,
    receipts: &dyn Fn(&Path) -> bool,
) -> Result<bool, FolderError> {
    match step_check(git, folder, record, request, head, tip, receipts) {
        Ok(Joined::Contained | Joined::Merged) => Ok(true),
        Ok(Joined::ByContent) | Err(FolderError::NotJoined { .. }) => Ok(false),
        Err(other) => Err(other),
    }
}
