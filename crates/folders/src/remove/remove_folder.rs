//! remove_folder: the body of remove_set_aside (SPEC-folders WO-folders-5, WO-folders-8).
//! No unit test: presence comes first and needs git, and the rest runs git and appends to the op log.
//! unsaved_refusal_tests covers the unsaved refusal, remove_step_for_tests the folder's kind, HEAD and containment,
//! joined_by_merge_tests the joined decision from a merge, step_refusal_tests each refusal, repeat_step_for_tests a
//! repeated op, and remove_op_tests the op as data; attempts_refusal's header names the tests of the attempts check.
//! The ZITs that cover it are named in remove_set_aside.rs's header, and in tests/folders/set_aside.rs (a present
//! folder set aside until finish_set_aside, an untracked file refused before anything moves, a folder with `modules`
//! removed in place) and removal_receipts.rs (the receipts matcher).

use std::path::{Path, PathBuf};

use gitio::Git;

use super::attempts_refusal::attempts_refusal;
use super::delete_folder_refs::delete_folder_refs;
use super::folder_state::folder_state;
use super::listed_worktree::listed_worktree;
use super::step_check::step_check;
use super::unsaved_refusal::unsaved_refusal;
use super::Removed;
use crate::drop_request::gone_snapshot_differs;
use crate::make::FolderError;
use crate::plan::snap_ref;
use crate::presence::{folder_presence, Presence};
use crate::record::FolderKind;
use crate::teardown::{name_set_aside, SetAside, Teardown};

/// remove_set_aside's contract: a gone request folder whose snapshot's tree differs from its branch tip's
/// (gone_snapshot_differs) is NotRemovedUnsaved, with nothing changed, before the join check; `receipts` lets
/// step_check take a branch not contained in its zone as joined when merged_into_zone says the zone holds its work,
/// and the folder's teardown is named (name_set_aside) so a present folder is set aside rather than deleted under the
/// lock. Answers how the folder was found, and the folders set aside, whose files the caller deletes with
/// finish_set_aside once it holds no lock (empty for a gone folder, or for a repeat that ran no step).
pub(crate) fn remove_folder(
    git: &Git,
    folder: &Path,
    saved: bool,
    refused: &[PathBuf],
    cap: Option<u64>,
    receipts: &dyn Fn(&Path) -> bool,
    actor: &str,
) -> Result<(Removed, Vec<SetAside>), FolderError> {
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
    // A zone record reads no snapshot ref (it has no request to name one), so it reaches step_check's ZoneFolder.
    let (request, snap_name, snap_tip) = match (record.kind, &record.request) {
        (FolderKind::Attempt(k), _) => {
            return Err(FolderError::AttemptFolder {
                path: folder.to_path_buf(),
                k,
            })
        }
        (FolderKind::Zone, _) => (String::new(), String::new(), None),
        (FolderKind::Request, Some(request)) => {
            let snap_name = snap_ref(&record.zone, request).map_err(FolderError::Plan)?;
            let snap_tip = git.read_ref(&snap_name).map_err(FolderError::Git)?;
            (request.clone(), snap_name, snap_tip)
        }
        (FolderKind::Request, None) => return Err(not_a_folder("its record names no request")),
    };
    // A gone folder's snapshot with a tree its branch tip lacks holds work no branch keeps, joined or not.
    if gone_snapshot_differs(git, gone.is_some(), snap_tip.as_ref(), &tip)? {
        return Err(FolderError::NotRemovedUnsaved {
            path: folder.to_path_buf(),
            refused: vec![],
            cap: None,
        });
    }
    step_check(git, folder, &record, &request, &head, &tip, Some(receipts))?;
    // Only a request record reaches here: step_check answered ZoneFolder for a zone record.
    attempts_refusal(git, folder, &record.zone, &request)?;
    let teardowns = name_set_aside(vec![Teardown {
        path: worktree.path,
        admin_dir,
        gone: gone.clone(),
        set_aside: None,
    }]);
    let snap = snap_tip.as_ref().map(|oid| (snap_name.as_str(), oid));
    let aside = delete_folder_refs(git, folder, &head, &tip, snap, actor, &teardowns)?;
    Ok((gone.map_or(Removed::Present, |evidence| Removed::Gone { evidence }), aside))
}
