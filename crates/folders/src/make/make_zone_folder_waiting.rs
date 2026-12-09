//! Makes a zone's standing folder: a worktree on zone/<zone>, sparse or whole, making the branch through the op log
//! when it is new; waiting a bounded time for a held folders lock.
//! No unit test: it takes a lock, appends to the op log, runs git and writes files. zone_branch_tests,
//! sparse_paths_tests, zone_sparse_paths_tests, zone_start_for_tests, branch_step_after_tests,
//! repeat_decision_tests, skip_refill_tests, refill_cone_tests and branch_holder_tests cover its decisions.
//! tests/folders/whole.rs covers a whole zone folder, made and repeated, and one made with no paths.
//! tests/folders/folders_wait.rs covers the bound through make_request_folder_waiting, which takes the same lock.
//! The integration group is to cover, in a throwaway repository: a zone folder on an existing zone/<zone> uses
//! the branch as it is, at its tip with HEAD on the branch, and logs no branch op; with no zone branch and a start
//! commit, the branch is made at the start by an op logged in wuji/oplog.jsonl; with neither, ZoneBranchMissing; a
//! second call refills the folder (finishing a fill that was interrupted) and answers the same record; a repeat on a
//! folder with unmerged entries returns the record and leaves the folder untouched.

use std::time::Duration;

use gitio::Oid;

use super::attach_head::attach_head;
use super::check_before_make::check_before_make;
use super::fill_folder::fill_folder;
use super::make_branch::make_branch;
use super::refill_folder::refill_folder;
use super::with_folders_lock::with_folders_lock;
use super::zone_start_for::zone_start_for;
use super::{FolderError, FolderSetup, ZoneStart};
use crate::plan::{zone_branch, zone_sparse_paths};
use crate::record::{FolderKind, FolderRecord};

/// Makes `zone`'s folder at setup.path, holding `paths`, and returns its record. `paths` are the zone's paths, its
/// in-repo dependencies and the root build files, given by the caller and cleaned by zone_sparse_paths: an empty
/// list is the empty cone (the top-level files only), and "." makes the folder whole. Under the folders lock, keyed
/// `folders:make:zone/<zone>` (a lock held by a live process is waited for up to `folders_wait`, then refused as
/// FolderError::Lock with nothing made; zero refuses at once; a dead holder is taken over without waiting): the base is zone/<zone>'s tip, else `start`, else ZoneBranchMissing; when the folder
/// exists and differs only in its base and needed paths, refills it (untouched when its index has unmerged entries) and
/// answers its record; refuses a different folder, the zone branch checked out elsewhere, and free disk under the
/// floor, all before the branch or worktree is made. A missing zone branch is made at `start` through make_branch,
/// never by git's `worktree add -b`; an existing one is used as it is. The worktree is added detached at the base and
/// its HEAD pointed at the branch; then git's lock file is written, then the record with the folder's volume, and
/// the folder filled (fill_folder). A repeat on a whole folder leaves it as it is (refill_folder).
///
/// The caller runs oplog::recover first, as apply requires.
pub fn make_zone_folder_waiting(
    setup: &FolderSetup,
    zone: &str,
    paths: &[String],
    start: Option<&Oid>,
    folders_wait: Duration,
) -> Result<FolderRecord, FolderError> {
    let zb = zone_branch(zone).map_err(FolderError::Plan)?;
    let cone = zone_sparse_paths(paths, &[]).map_err(FolderError::Plan)?;
    let git = setup.git;
    let common = git.common_dir().map_err(FolderError::Git)?;
    with_folders_lock(git, &common, &format!("folders:make:{zb}"), folders_wait, setup.pids, || {
        let tip = git.read_ref(&format!("refs/heads/{zb}")).map_err(FolderError::Git)?;
        let zone_start = zone_start_for(tip.as_ref(), start, &zb)?;
        let base = match &zone_start {
            ZoneStart::Existing(oid) | ZoneStart::Create(oid) => oid.clone(),
        };
        let wanted = FolderRecord {
            kind: FolderKind::Zone,
            zone: zone.to_string(),
            request: None,
            base: base.clone(),
            work_order_paths: cone.clone(),
            needed_paths: Vec::new(),
            parent: None,
        };
        if let Some(existing) = check_before_make(setup, &wanted, &zb)? {
            return refill_folder(git, &setup.path, existing);
        }
        if let ZoneStart::Create(_) = zone_start {
            make_branch(git, &setup.actor, &common, &zb, &base)?;
        }
        git.worktree_add(&setup.path, &base, None).map_err(FolderError::Git)?;
        attach_head(git, &setup.path, &zb)?;
        fill_folder(git, &setup.path, &wanted, &[], &cone)?;
        Ok(wanted)
    })
}
