use std::path::Path;

use gitio::Git;

use super::attempts_refusal::attempts_refusal;
use super::delete_folder_refs::delete_folder_refs;
use super::folder_state::folder_state;
use super::step_check::step_check;
use super::unsaved_refusal::unsaved_refusal;
use super::{head_refusal, recorded_removed, ContentOn, FolderRefs, JoinReads, Joined, Removed, SavedState};
use crate::drop_request::{gone_snapshot_differs, locate_folder};
use crate::make::{not_a_folder, FolderError};
use crate::plan::snap_ref;
use crate::record::FolderKind;
use crate::teardown::{FolderLocks, name_set_aside, SetAside, Teardown};

pub(crate) fn remove_folder(
    git: &Git,
    folder: &Path,
    state: SavedState<'_>,
    receipts: &dyn Fn(&Path) -> bool,
    origin: &str,
    actor: &str,
    locks: FolderLocks<'_>,
) -> Result<(Removed, Vec<SetAside>), FolderError> {
    let (worktree, gone) = locate_folder(git, folder)?;
    let Some(admin_dir) = worktree.admin_dir.clone() else {
        return Err(not_a_folder(folder, "git keeps no admin folder for it, so it is not a Wuji folder"));
    };
    let (head, tip, record) = folder_state(git, folder, &worktree, &admin_dir, gone.is_some())?;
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
        (FolderKind::Request, None) => return Err(not_a_folder(folder, "its record names no request")),
    };
    head_refusal(folder, &record, &request, &head)?;
    if gone.is_none() {
        if let Some(err) = unsaved_refusal(folder, state.saved, state.refused, state.cap) {
            return Err(err);
        }
    }
    if gone_snapshot_differs(git, gone.is_some(), snap_tip.as_ref(), &tip)? {
        return Err(FolderError::NotRemovedUnsaved {
            path: folder.to_path_buf(),
            refused: vec![],
            cap: None,
        });
    }
    let keep = match step_check(
        git,
        folder,
        &record,
        &request,
        &head,
        &tip,
        JoinReads {
            origin: Some(origin),
            recorded: &|| recorded_removed(git, &head, &tip),
            receipts,
        },
    )? {
        Joined::Recorded(on) => on,
        Joined::ByContent(on) => Some(on),
        Joined::Merged => Some(ContentOn::Zone),
        Joined::Contained => None,
    }
    .map(|on| (record.zone.as_str(), request.as_str(), on));
    attempts_refusal(git, folder, &record.zone, &request)?;
    let teardowns = name_set_aside(vec![Teardown {
        path: worktree.path,
        admin_dir,
        gone: gone.clone(),
        set_aside: None,
    }]);
    let snap = snap_tip.as_ref().map(|oid| (snap_name.as_str(), oid));
    let (aside, kept) = delete_folder_refs(
        git,
        folder,
        FolderRefs { branch: &head, tip: &tip, snap, keep },
        actor,
        &teardowns,
        locks.pids,
        locks.folders_wait,
    )?;
    match gone {
        Some(evidence) => Ok((Removed::Gone { evidence, kept }, aside)),
        None => Ok((Removed::Present { kept }, aside)),
    }
}
