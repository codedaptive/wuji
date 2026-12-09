//! drop_request_set_aside: removes a request folder whether or not its branch joined, keeping what remove would lose
//! (SPEC-folders WO-folders-5 "Drop", WO-folders-8 "The teardown's order", "Set aside").
//! No unit test: it runs git and appends to the op log; kept_refs_tests and drop_op_tests cover the kept refs and
//! the op as data. tests/folders/drop.rs covers it: an unjoined saved folder (branch kept, files set aside until
//! finish_set_aside), an unsaved one after a snapshot (snapshot kept too), a joined saved one (Nothing), a partner
//! holder present or gone (PartnerOf, nothing changed), a folder paused on a conflict, a gone unjoined folder, a gone
//! folder whose snapshot differs from the tip (joined and unjoined), one whose snapshot equals it, and a folder with a
//! change only git's status sees.

use std::path::{Path, PathBuf};

use gitio::{Git, Oid, Worktree};
use oplog::new_op_id;

use super::{apply_drop, gone_snapshot_differs, kept_refs, partner_holders, Dropped};
use crate::make::FolderError;
use crate::plan::snap_ref;
use crate::presence::{folder_presence, GoneEvidence, Presence};
use crate::record::{FolderKind, FolderRecord};
use crate::remove::{attempts_refusal, folder_state, listed_worktree, step_check, unsaved_refusal};
use crate::teardown::{name_set_aside, SetAside, Teardown};

/// Drops the request folder at `folder`, present or gone. Refused as remove refuses, with nothing changed: not a
/// listed folder (NotAFolder), FolderUnreachable, a file the cap refused (`refused`, `cap`: NotRemovedUnsaved), an
/// attempt or zone folder, a missing zone branch, attempts remaining; and NotRemovedUnsaved when the folder is
/// present, not `saved` and has no snapshot ref, since nothing would keep its files. The branch is joined as
/// remove_set_aside reads it with `receipts`; not joined is no refusal. While a request folder git lists names this
/// request as a partner, answers PartnerOf naming each, with nothing changed. Otherwise one folder-drop op by `actor`
/// creates the kept refs (kept_refs: `branch` at the tip when not joined, `snapshot` at the snapshot ref's commit when
/// present and not `saved`, or gone with a snapshot ref whose tree differs from the tip's), deletes the branch and
/// the snapshot ref, and tears the folder down, a present one set aside. Answers Kept naming the refs, or Nothing when
/// none were kept, with the folders set aside for the caller's finish_set_aside; a failed op is apply_drop's refusal.
pub fn drop_request_set_aside(
    git: &Git,
    folder: &Path,
    saved: bool,
    refused: &[PathBuf],
    cap: Option<u64>,
    receipts: &dyn Fn(&Path) -> bool,
    actor: &str,
) -> Result<(Dropped, Vec<SetAside>), FolderError> {
    let (worktree, gone) = locate(git, folder)?;
    let present = gone.is_none();
    if present {
        if let Some(err) = unsaved_refusal(folder, true, refused, cap) {
            return Err(err);
        }
    }
    // folder_presence answers Ok only for an entry with an admin folder; the fallback keeps that rule without a panic.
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

/// NotAFolder naming `folder` as the caller gave it.
fn not_a_folder(folder: &Path, reason: &str) -> FolderError {
    FolderError::NotAFolder {
        path: folder.to_path_buf(),
        reason: reason.to_string(),
    }
}

/// The entry git lists at `folder` and the evidence it is gone (None: present). No entry, or folder_presence's
/// NotAFolder, is NotAFolder naming `folder`; Unreachable is FolderUnreachable.
fn locate(git: &Git, folder: &Path) -> Result<(Worktree, Option<GoneEvidence>), FolderError> {
    let worktrees = git.worktree_list().map_err(FolderError::Git)?;
    let worktree = listed_worktree(&worktrees, folder).ok_or_else(|| not_a_folder(folder, "git lists no worktree there"))?;
    let presence = folder_presence(git, &worktree).map_err(|e| match e {
        FolderError::NotAFolder { reason, .. } => not_a_folder(folder, &reason),
        other => other,
    })?;
    match presence {
        Presence::Present => Ok((worktree, None)),
        Presence::Gone { evidence } => Ok((worktree, Some(evidence))),
        Presence::Unreachable { why } => Err(FolderError::FolderUnreachable {
            path: folder.to_path_buf(),
            why,
        }),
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

/// step_check's answer as a fact: Ok is joined, NotJoined is not; any other refusal (ZoneFolder, NotAFolder,
/// ZoneBranchMissing, git's errors) is returned. step_check answers NotJoined only once the kind and HEAD checks pass.
fn is_joined(
    git: &Git,
    folder: &Path,
    record: &FolderRecord,
    request: &str,
    head: &str,
    tip: &Oid,
    receipts: &dyn Fn(&Path) -> bool,
) -> Result<bool, FolderError> {
    match step_check(git, folder, record, request, head, tip, Some(receipts)) {
        Ok(()) => Ok(true),
        Err(FolderError::NotJoined { .. }) => Ok(false),
        Err(other) => Err(other),
    }
}
