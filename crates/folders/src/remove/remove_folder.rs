use std::path::{Path, PathBuf};
use std::time::Duration;

use gitio::Git;
use oplog::PidProbe;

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

#[allow(clippy::too_many_arguments)]
pub(crate) fn remove_folder(
    git: &Git,
    folder: &Path,
    saved: bool,
    refused: &[PathBuf],
    cap: Option<u64>,
    receipts: &dyn Fn(&Path) -> bool,
    actor: &str,
    pids: &dyn PidProbe,
    folders_wait: Duration,
) -> Result<(Removed, Vec<SetAside>), FolderError> {
    let not_a_folder = |reason: &str| FolderError::NotAFolder {
        path: folder.to_path_buf(),
        reason: reason.to_string(),
    };
    let worktrees = git.worktree_list().map_err(FolderError::Git)?;
    let Some(worktree) = listed_worktree(&worktrees, folder) else {
        return Err(not_a_folder("git lists no worktree there"));
    };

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

    let Some(admin_dir) = worktree.admin_dir.clone() else {
        return Err(not_a_folder("git keeps no admin folder for it, so it is not a Wuji folder"));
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
        (FolderKind::Request, None) => return Err(not_a_folder("its record names no request")),
    };

    if gone_snapshot_differs(git, gone.is_some(), snap_tip.as_ref(), &tip)? {
        return Err(FolderError::NotRemovedUnsaved {
            path: folder.to_path_buf(),
            refused: vec![],
            cap: None,
        });
    }
    step_check(git, folder, &record, &request, &head, &tip, receipts)?;

    attempts_refusal(git, folder, &record.zone, &request)?;
    let teardowns = name_set_aside(vec![Teardown {
        path: worktree.path,
        admin_dir,
        gone: gone.clone(),
        set_aside: None,
    }]);
    let snap = snap_tip.as_ref().map(|oid| (snap_name.as_str(), oid));
    let aside = delete_folder_refs(git, folder, &head, &tip, snap, actor, &teardowns, pids, folders_wait)?;
    Ok((gone.map_or(Removed::Present, |evidence| Removed::Gone { evidence }), aside))
}
