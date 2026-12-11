//! uninit_folder_checks: the read for `ccwuji uninit`'s first check that no file can answer (SPEC-folders WO-folders-5
//! "uninit_folder_checks"): gone folders whose last snapshot may hold work, and folders that cannot be reached.
//! No unit test: it runs git and reads each folder's presence from disk. tests/folders/uninit_checks.rs covers it in
//! a throwaway repository (uninit_checks_report_only_unreachable_or_gone_snapshots_with_work): a gone request and a
//! gone attempt whose snapshot's tree differs, a gone request whose branch is deleted, a gone attempt whose try
//! branch is deleted, an unreachable folder, and a gone folder with an equal tree or no snapshot ref, which it does
//! not name.

use gitio::{Git, Worktree};

use super::listed_wuji_folders::listed_wuji_folders;
use super::FolderLeft;
use crate::drop_request::gone_snapshot_differs;
use crate::make::FolderError;
use crate::plan::{snap_ref, TRYSNAP_REF_PREFIX};
use crate::presence::{folder_presence, Presence};
use crate::record::{FolderKind, FolderRecord};

/// Every folder git lists with a Wuji record, in list order, read by its presence: Present is not named (cli reads it
/// with snapshot's folder_saved_state); Unreachable is FolderLeft::Unreachable with why; Gone is GoneSnapshot when it
/// is a request or attempt folder whose snapshot ref exists and either its tree differs from the branch tip's
/// (gone_snapshot_differs) or git lists no tip. Joins are not read. It changes nothing and takes no lock. git's
/// refusals are Git; a record git cannot read is Io or Record; a name the plan refuses is Plan.
pub fn uninit_folder_checks(git: &Git) -> Result<Vec<FolderLeft>, FolderError> {
    let mut left = Vec::new();
    for (worktree, record) in listed_wuji_folders(git)? {
        match folder_presence(git, &worktree)? {
            Presence::Present => {}
            Presence::Unreachable { why } => left.push(FolderLeft::Unreachable { path: worktree.path, why }),
            Presence::Gone { .. } => left.extend(gone_snapshot(git, worktree, &record)?),
        }
    }
    Ok(left)
}

/// GoneSnapshot for a gone folder whose snapshot may hold work no branch keeps; None for a zone folder, a record with
/// no request, no snapshot ref, or a snapshot whose tree the branch tip has.
fn gone_snapshot(git: &Git, worktree: Worktree, record: &FolderRecord) -> Result<Option<FolderLeft>, FolderError> {
    let snapshot_ref = match (record.kind, &record.request) {
        (FolderKind::Request, Some(request)) => snap_ref(&record.zone, request).map_err(FolderError::Plan)?,
        (FolderKind::Attempt(k), Some(request)) => format!("{TRYSNAP_REF_PREFIX}{}/{request}/{k}", record.zone),
        _ => return Ok(None),
    };
    let Some(snapshot) = git.read_ref(&snapshot_ref).map_err(FolderError::Git)? else {
        return Ok(None);
    };
    // A gone request or attempt whose branch was deleted lists HEAD as all zeros, naming no commit to compare with.
    let tip = worktree.head.as_ref().filter(|head| !head.as_str().bytes().all(|b| b == b'0'));
    let held = match tip {
        None => true,
        Some(tip) => gone_snapshot_differs(git, true, Some(&snapshot), tip)?,
    };
    Ok(held.then_some(FolderLeft::GoneSnapshot {
        path: worktree.path,
        snapshot_ref,
        snapshot,
    }))
}
