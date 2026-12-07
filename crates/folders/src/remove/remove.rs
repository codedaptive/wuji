//! Removes a request folder whose work has joined, present or gone (SPEC-folders WO-folders-5, WO-folders-8): its
//! worktree, its branch and its snapshot ref by one journalled folder-remove op (delete_folder_refs). No unit test:
//! presence comes first and needs git, and the rest runs git and appends to the op log. unsaved_refusal_tests covers
//! the unsaved refusal, remove_step_for_tests the folder's kind, HEAD and containment, step_refusal_tests each
//! refusal, repeat_step_for_tests a repeated op, and remove_op_tests the op as data; attempts_refusal's header names
//! the tests of the attempts check. The op's intent is written before its step removes the worktree, so a kill during
//! the step leaves the intent open; oplog::recover closes it failed, nothing moved, and the repeat finds the folder
//! gone (removed as gone) or its entry removed (NotAFolder: git lists no worktree there), and the joined branch goes in
//! the next sweep (sweep_refs). tests/folders/removal.rs covers, in a throwaway repository: a joined, saved request
//! folder is removed with its branch and snapshot ref deleted by one folder-remove op, and a repeat after the branch
//! was made again at the same tip deletes it again; a folder deleted by hand is removed as gone in one op; a parent
//! refusing reading (mode 000) and a gone folder whose record names another volume are FolderUnreachable, with
//! nothing changed; unsaved work and a capped file are NotRemovedUnsaved; a branch not joined is NotJoined; a detached
//! HEAD, an unborn branch, a wrong branch and a worktree with no record each refuse with NotAFolder; a zone folder is
//! ZoneFolder; a missing zone branch is ZoneBranchMissing; an untracked file in the folder is git's refusal, with
//! the lock file kept; a snapshot ref moved during the op, or a repeat with the branch moved, is RemovedRefsLeft; a
//! git error in the step passes through as Git, and one in the op's ref transaction comes back as Oplog(Git), since
//! apply_teardown wraps every op log error but the step's own as Oplog. tests/folders/attempts_remove.rs covers the
//! AttemptsRemain cases attempts_refusal's header names, and an attempt folder being AttemptFolder, with nothing
//! changed.

use std::path::{Path, PathBuf};

use gitio::Git;

use super::attempts_refusal::attempts_refusal;
use super::delete_folder_refs::delete_folder_refs;
use super::folder_state::folder_state;
use super::listed_worktree::listed_worktree;
use super::remove_step_for::remove_step_for;
use super::step_refusal::step_refusal;
use super::unsaved_refusal::unsaved_refusal;
use super::Removed;
use crate::make::FolderError;
use crate::plan::{request_branch, snap_ref, zone_branch};
use crate::presence::{folder_presence, Presence};
use crate::record::FolderKind;
use crate::teardown::Teardown;

/// Removes the request folder at `folder`. First its presence: no non-bare worktree git lists there is NotAFolder;
/// folder_presence's refusals pass through, a NotAFolder naming `folder`; Unreachable is FolderUnreachable naming `folder` and why, with nothing
/// changed. Present: `saved` is snapshot's folder_saved_state(..).saved for it; false, or any file in `refused` (those
/// the snapshot size cap of `cap` bytes refused), is NotRemovedUnsaved before any other git run. Gone: no saved check,
/// since no files remain; HEAD, tip and record come from git's entry and its admin folder (folder_state). Then, for
/// both: a HEAD with no branch or no commit, a worktree with no folder record, a request record with no request, or
/// HEAD on another branch than the record's request branch is NotAFolder; an attempt folder is AttemptFolder; a zone
/// folder is ZoneFolder; a missing zone branch is ZoneBranchMissing; a branch not contained in its zone branch is
/// NotJoined; a request whose attempt branches or attempt folders remain is AttemptsRemain (attempts_refusal), with
/// nothing changed; the next step is keep or drop_attempts. Then delete_folder_refs runs one folder-remove op in the
/// teardown's order: its intent, the lock file off, git's worktree remove without force (git refuses modified or
/// untracked files: Git, the lock file written back, nothing removed), the branch and snapshot ref deleted. Answers
/// Removed::Present or Removed::Gone with the evidence. The caller holds the lock and runs oplog::recover first.
pub fn remove(
    git: &Git,
    folder: &Path,
    saved: bool,
    refused: &[PathBuf],
    cap: Option<u64>,
    actor: &str,
) -> Result<Removed, FolderError> {
    let not_a_folder = |reason: &str| FolderError::NotAFolder {
        path: folder.to_path_buf(),
        reason: reason.to_string(),
    };
    let worktrees = git.worktree_list().map_err(FolderError::Git)?;
    let Some(worktree) = listed_worktree(&worktrees, folder) else {
        return Err(not_a_folder("git lists no worktree there"));
    };
    // A refusal names the folder as the caller gave it, not as git lists it.
    let presence = folder_presence(git, &worktree).map_err(|e| match e {
        FolderError::NotAFolder { reason, .. } => not_a_folder(&reason),
        other => other,
    })?;
    let gone = match presence {
        Presence::Present => None,
        Presence::Gone { evidence } => Some(evidence),
        Presence::Unreachable { why } => {
            return Err(FolderError::FolderUnreachable {
                path: folder.to_path_buf(),
                why,
            })
        }
    };
    if gone.is_none() {
        if let Some(err) = unsaved_refusal(folder, saved, refused, cap) {
            return Err(err);
        }
    }
    // folder_presence answers Ok only for an entry with an admin folder; the fallback keeps that rule without a panic.
    let Some(admin_dir) = worktree.admin_dir.clone() else {
        return Err(not_a_folder("git keeps no admin folder for it, so it is not a Wuji folder"));
    };
    let (head, tip, record) = folder_state(git, folder, &worktree, &admin_dir, gone.is_some())?;
    let request = match (record.kind, &record.request) {
        (FolderKind::Attempt(k), _) => {
            return Err(FolderError::AttemptFolder {
                path: folder.to_path_buf(),
                k,
            })
        }
        (FolderKind::Zone, _) => String::new(),
        (FolderKind::Request, Some(request)) => request.clone(),
        (FolderKind::Request, None) => return Err(not_a_folder("its record names no request")),
    };
    let zone_short = zone_branch(&record.zone).map_err(FolderError::Plan)?;
    let zone_ref = format!("refs/heads/{zone_short}");
    let (expected, merge_base) = match record.kind {
        // remove_step_for answers ZoneFolder for a zone record before it reads either; an attempt record
        // returned AttemptFolder above, so it never reaches here.
        FolderKind::Zone | FolderKind::Attempt(_) => (String::new(), None),
        FolderKind::Request => {
            let rb = request_branch(&record.zone, &request).map_err(FolderError::Plan)?;
            let zone_tip = git
                .read_ref(&zone_ref)
                .map_err(FolderError::Git)?
                .ok_or(FolderError::ZoneBranchMissing { branch: zone_short })?;
            (format!("refs/heads/{rb}"), git.merge_base(&tip, &zone_tip).map_err(FolderError::Git)?)
        }
    };
    let step = remove_step_for(record.kind, &expected, &head, &tip, merge_base.as_ref());
    if let Some(err) = step_refusal(step, folder, &record.zone, &head, &expected, &zone_ref) {
        return Err(err);
    }
    // Only a request record reaches here: step_refusal answered ZoneFolder for a zone record.
    attempts_refusal(git, folder, &record.zone, &request)?;
    let snap_name = snap_ref(&record.zone, &request).map_err(FolderError::Plan)?;
    let snap_tip = git.read_ref(&snap_name).map_err(FolderError::Git)?;
    let teardown = Teardown {
        path: worktree.path,
        admin_dir,
        gone: gone.clone(),
    };
    let snap = snap_tip.as_ref().map(|oid| (snap_name.as_str(), oid));
    delete_folder_refs(git, folder, &head, &tip, snap, actor, &teardown)?;
    Ok(gone.map_or(Removed::Present, |evidence| Removed::Gone { evidence }))
}
